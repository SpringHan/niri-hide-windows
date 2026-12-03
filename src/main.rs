mod niri;
mod state;

use std::collections::HashSet;
use std::io::Write;
use std::process::{Command, Stdio};

use clap::{Parser, Subcommand};

use niri::{Window, Workspace};
use state::HiddenWindow;

const SEPARATOR: &str = "-------";
const FUZZEL_PROMPT: &str = "restore> ";

#[derive(Parser)]
#[command(
    name = "niri-hide-windows",
    version,
    about = "Hide and restore niri windows using the stash workspace"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Hide the focused window in the stash workspace.
    Hide,
    /// Pick a window in the stash workspace and restore it to the current workspace.
    Restore,
    /// Restore the first window hidden from the current workspace.
    RestoreFirst,
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Hide => hide(),
        Commands::Restore => restore(),
        Commands::RestoreFirst => restore_first(),
    };

    if let Err(message) = result {
        eprintln!("niri-hide-windows: {message}");
        std::process::exit(1);
    }
}

fn hide() -> Result<(), String> {
    let window = niri::focused_window()?.ok_or("there is no focused window")?;
    let workspaces = niri::workspaces()?;
    let origin = workspaces
        .iter()
        .find(|workspace| workspace.id == window.workspace_id)
        .ok_or_else(|| {
            format!(
                "niri did not report workspace {} for window {}",
                window.workspace_id, window.id
            )
        })?;

    if origin.name.as_deref() == Some(niri::STASH_WORKSPACE) {
        return Err(format!(
            "window \"{}\" is already in the stash workspace",
            window.title
        ));
    }

    let record = HiddenWindow {
        window_id: window.id,
        workspace_id: origin.id,
        workspace_name: origin.name.clone(),
    };

    let mut records = state::load()?;
    records.retain(|existing| existing.window_id != window.id);
    records.push(record);
    // Record before moving, so an interrupted run cannot hide a window silently.
    state::save(&records)?;

    if let Err(error) = niri::move_window_to_workspace(window.id, niri::STASH_WORKSPACE, false) {
        records.retain(|existing| existing.window_id != window.id);
        let _ = state::save(&records);
        return Err(error);
    }

    println!("Hid \"{}\".", window.title);
    Ok(())
}

fn restore() -> Result<(), String> {
    let workspaces = niri::workspaces()?;
    let current = niri::focused_workspace(&workspaces)?;
    if current.name.as_deref() == Some(niri::STASH_WORKSPACE) {
        return Err("focus another workspace before restoring a window".to_owned());
    }

    let stash_windows = stash_windows(&workspaces, &niri::windows()?);
    let mut records = state::load()?;
    if prune(&mut records, &stash_windows) {
        state::save(&records)?;
    }

    if stash_windows.is_empty() {
        println!("No windows in the stash workspace.");
        return Ok(());
    }

    let entries = restore_entries(&records, &stash_windows, current);
    let Some(choice) = pick_window(&entries)? else {
        return Ok(());
    };
    let Some(entry) = entries.get(choice) else {
        return Err(format!("fuzzel returned an invalid selection: {choice}"));
    };

    match entry {
        RestoreEntry::Separator => Ok(()),
        RestoreEntry::Window(window) => {
            move_to_workspace_and_focus(window.id, &current.reference())?;
            records.retain(|record| record.window_id != window.id);
            state::save(&records)?;
            println!("Restored \"{}\".", window.title);
            Ok(())
        }
    }
}

fn restore_first() -> Result<(), String> {
    let workspaces = niri::workspaces()?;
    let current = niri::focused_workspace(&workspaces)?;
    if current.name.as_deref() == Some(niri::STASH_WORKSPACE) {
        return Err("focus another workspace before restoring a window".to_owned());
    }

    let stash_windows = stash_windows(&workspaces, &niri::windows()?);

    let mut records = state::load()?;
    if prune(&mut records, &stash_windows) {
        state::save(&records)?;
    }

    let Some(position) = restore_first_position(&records, current) else {
        return Ok(());
    };

    let window_id = records[position].window_id;
    let title = stash_windows
        .iter()
        .find(|window| window.id == window_id)
        .map(|window| window.title.as_str())
        .unwrap_or("window");

    move_to_workspace_and_focus(window_id, &current.reference())?;
    records.remove(position);
    state::save(&records)?;
    println!("Restored \"{title}\".");
    Ok(())
}

/// `--focus true` only keeps an already-focused window focused; it does not focus a
/// window moved from another workspace. Focus it explicitly afterwards.
fn move_to_workspace_and_focus(window_id: u64, reference: &str) -> Result<(), String> {
    niri::move_window_to_workspace(window_id, reference, true)?;
    niri::focus_window(window_id)
}

/// Prefer the newest window hidden from the current workspace, but fall back to the
/// newest tracked window. Records are appended on hide, so the end of the file is newest.
fn restore_first_position(records: &[HiddenWindow], current: &Workspace) -> Option<usize> {
    records
        .iter()
        .rposition(|record| state::was_in_workspace(record, current))
        .or_else(|| records.len().checked_sub(1))
}

fn stash_windows(workspaces: &[Workspace], windows: &[Window]) -> Vec<Window> {
    let Some(stash) = workspaces
        .iter()
        .find(|workspace| workspace.name.as_deref() == Some(niri::STASH_WORKSPACE))
    else {
        return Vec::new();
    };

    windows
        .iter()
        .filter(|window| window.workspace_id == stash.id)
        .cloned()
        .collect()
}

/// Drop records for windows that no longer exist or are no longer in stash.
fn prune(records: &mut Vec<HiddenWindow>, stash_windows: &[Window]) -> bool {
    let before = records.len();
    let mut seen = HashSet::new();
    records.retain(|record| {
        seen.insert(record.window_id)
            && stash_windows
                .iter()
                .any(|window| window.id == record.window_id)
    });
    before != records.len()
}

#[derive(Debug, PartialEq, Eq)]
enum RestoreEntry {
    Separator,
    Window(Window),
}

/// Windows hidden from the current workspace go first, in hide order. The
/// separator only exists when there is something on both sides of it.
fn restore_entries(
    records: &[HiddenWindow],
    stash_windows: &[Window],
    current: &Workspace,
) -> Vec<RestoreEntry> {
    let tracked_position = |window: &Window| {
        records
            .iter()
            .position(|record| record.window_id == window.id)
    };

    let mut from_current = Vec::new();
    let mut other = Vec::new();
    for window in stash_windows {
        match tracked_position(window) {
            Some(position) if state::was_in_workspace(&records[position], current) => {
                from_current.push((position, window));
            }
            position => other.push((position, window)),
        }
    }

    from_current.sort_by_key(|(position, _)| *position);
    other.sort_by_key(|(position, window)| {
        (
            position.is_none(),
            position.unwrap_or(usize::MAX),
            window.id,
        )
    });

    let mut entries = Vec::with_capacity(stash_windows.len() + 1);
    entries.extend(
        from_current
            .iter()
            .map(|(_, window)| RestoreEntry::Window((*window).clone())),
    );
    if !from_current.is_empty() && !other.is_empty() {
        entries.push(RestoreEntry::Separator);
    }
    entries.extend(
        other
            .iter()
            .map(|(_, window)| RestoreEntry::Window((*window).clone())),
    );
    entries
}

fn pick_window(entries: &[RestoreEntry]) -> Result<Option<usize>, String> {
    // NUL separation keeps titles containing newlines from splitting entries.
    let mut input = String::new();
    for entry in entries {
        match entry {
            RestoreEntry::Separator => input.push_str(SEPARATOR),
            RestoreEntry::Window(window) => input.push_str(&window.title),
        }
        input.push('\0');
    }

    let mut child = Command::new("fuzzel")
        .args([
            "--dmenu0",
            "--index",
            "--no-sort",
            "--only-match",
            "--prompt",
            FUZZEL_PROMPT,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("failed to run fuzzel: {error}"))?;

    let mut stdin = child.stdin.take().ok_or("failed to open fuzzel's stdin")?;
    let write_result = stdin.write_all(input.as_bytes());
    drop(stdin);

    let output = child
        .wait_with_output()
        .map_err(|error| format!("failed to wait for fuzzel: {error}"))?;
    if let Err(error) = write_result {
        return Err(format!("failed to send the window list to fuzzel: {error}"));
    }

    let selection = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if selection.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stderr.trim().is_empty() {
            return Err(format!("fuzzel failed: {}", stderr.trim()));
        }
        // Escape is a normal way to cancel the picker.
        return Ok(None);
    }

    let index = selection
        .parse::<usize>()
        .map_err(|_| format!("fuzzel returned an unexpected selection: {selection}"))?;
    Ok(Some(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(id: u64, workspace_id: u64, title: &str) -> Window {
        Window {
            id,
            title: title.to_owned(),
            workspace_id,
        }
    }

    fn workspace(name: Option<&str>, id: u64) -> Workspace {
        Workspace {
            id,
            idx: id as u32,
            name: name.map(str::to_owned),
            is_focused: false,
        }
    }

    fn record(window_id: u64, workspace_id: u64, name: Option<&str>) -> HiddenWindow {
        HiddenWindow {
            window_id,
            workspace_id,
            workspace_name: name.map(str::to_owned),
        }
    }

    #[test]
    fn entries_put_current_workspace_first_behind_a_separator() {
        let records = vec![record(1, 1, Some("code")), record(2, 2, Some("browser"))];
        let stash = vec![
            window(2, 4, "browser window"),
            window(4, 4, "untracked window"),
            window(1, 4, "code window"),
        ];

        let entries = restore_entries(&records, &stash, &workspace(Some("code"), 1));

        assert_eq!(
            entries,
            vec![
                RestoreEntry::Window(window(1, 4, "code window")),
                RestoreEntry::Separator,
                RestoreEntry::Window(window(2, 4, "browser window")),
                RestoreEntry::Window(window(4, 4, "untracked window")),
            ]
        );
    }

    #[test]
    fn entries_have_no_separator_without_current_workspace_windows() {
        let records = vec![record(1, 1, Some("code"))];
        let stash = vec![
            window(1, 4, "code window"),
            window(4, 4, "untracked window"),
        ];

        let entries = restore_entries(&records, &stash, &workspace(Some("browser"), 2));

        assert_eq!(
            entries,
            vec![
                RestoreEntry::Window(window(1, 4, "code window")),
                RestoreEntry::Window(window(4, 4, "untracked window")),
            ]
        );
    }

    #[test]
    fn entries_have_no_separator_when_all_windows_are_from_current_workspace() {
        let records = vec![record(1, 1, Some("code")), record(2, 1, Some("code"))];
        let stash = vec![window(2, 4, "second hidden"), window(1, 4, "first hidden")];

        let entries = restore_entries(&records, &stash, &workspace(Some("code"), 1));

        assert_eq!(
            entries,
            vec![
                RestoreEntry::Window(window(1, 4, "first hidden")),
                RestoreEntry::Window(window(2, 4, "second hidden")),
            ]
        );
    }

    #[test]
    fn prune_removes_records_for_windows_outside_stash() {
        let mut records = vec![
            record(1, 1, Some("code")),
            record(2, 2, Some("browser")),
            record(2, 2, Some("browser")),
        ];
        let stash = vec![window(2, 4, "still hidden")];

        assert!(prune(&mut records, &stash));
        assert_eq!(records, vec![record(2, 2, Some("browser"))]);
    }

    #[test]
    fn restore_first_prefers_current_workspace_over_newest() {
        let records = vec![record(1, 1, Some("code")), record(2, 2, Some("browser"))];

        assert_eq!(
            restore_first_position(&records, &workspace(Some("code"), 1)),
            Some(0)
        );
    }

    #[test]
    fn restore_first_picks_the_newest_matching_record() {
        let records = vec![
            record(1, 1, Some("code")),
            record(2, 2, Some("browser")),
            record(3, 1, Some("code")),
        ];

        assert_eq!(
            restore_first_position(&records, &workspace(Some("code"), 1)),
            Some(2)
        );
    }

    #[test]
    fn restore_first_falls_back_to_the_newest_record() {
        let records = vec![
            record(1, 2, Some("browser")),
            record(2, 3, Some("application")),
        ];

        assert_eq!(
            restore_first_position(&records, &workspace(Some("code"), 1)),
            Some(1)
        );
    }

    #[test]
    fn restore_first_does_nothing_without_records() {
        assert_eq!(
            restore_first_position(&[], &workspace(Some("code"), 1)),
            None
        );
    }
}
