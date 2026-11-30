use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::niri::Workspace;

/// Tracking file used by every invocation. It is intentionally outside the
/// repository so that the binary never needs a writable config directory.
pub const STATE_PATH: &str = "/tmp/niri-hide-windows";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HiddenWindow {
    pub window_id: u64,
    pub workspace_id: u64,
    #[serde(default)]
    pub workspace_name: Option<String>,
}

/// Whether the window was hidden from this workspace.
///
/// Names survive workspace renumbering, while IDs are the only identity for
/// unnamed workspaces.
pub fn was_in_workspace(record: &HiddenWindow, workspace: &Workspace) -> bool {
    match (&record.workspace_name, &workspace.name) {
        (Some(hidden), Some(current)) => hidden == current,
        (None, None) => record.workspace_id == workspace.id,
        _ => false,
    }
}

pub fn load() -> Result<Vec<HiddenWindow>, String> {
    load_from(Path::new(STATE_PATH))
}

pub fn save(records: &[HiddenWindow]) -> Result<(), String> {
    save_to(Path::new(STATE_PATH), records)
}

fn load_from(path: &Path) -> Result<Vec<HiddenWindow>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!("cannot read {}: {error}", path.display()));
        }
    };

    if text.trim().is_empty() {
        return Ok(Vec::new());
    }

    serde_json::from_str(&text).map_err(|error| format!("cannot parse {}: {error}", path.display()))
}

fn save_to(path: &Path, records: &[HiddenWindow]) -> Result<(), String> {
    // An absent file means "nothing is hidden".
    if records.is_empty() {
        return match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
        };
    }

    let mut text = serde_json::to_string_pretty(records)
        .map_err(|error| format!("cannot serialize the hidden window list: {error}"))?;
    text.push('\n');

    // Write-then-rename keeps a crash from leaving a half-written file.
    // The random-ish name plus create_new avoids following a symlink that
    // another user could plant in the shared /tmp directory.
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos())
        .unwrap_or(0);
    let temporary = path.with_extension(format!("{}.{suffix}.tmp", std::process::id()));

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| format!("cannot create {}: {error}", temporary.display()))?;
    if let Err(error) = file.write_all(text.as_bytes()) {
        drop(file);
        let _ = fs::remove_file(&temporary);
        return Err(format!("cannot write {}: {error}", temporary.display()));
    }
    drop(file);

    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(format!("cannot replace {}: {error}", path.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temporary_path(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "niri-hide-windows-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        path
    }

    fn workspace(name: Option<&str>, id: u64) -> Workspace {
        Workspace {
            id,
            idx: id as u32,
            name: name.map(str::to_owned),
            is_focused: false,
        }
    }

    #[test]
    fn state_round_trips_and_disappears_when_empty() {
        let path = temporary_path("round-trip");
        let records = vec![HiddenWindow {
            window_id: 7,
            workspace_id: 1,
            workspace_name: Some("code".to_owned()),
        }];

        save_to(&path, &records).unwrap();
        assert_eq!(load_from(&path).unwrap(), records);

        save_to(&path, &[]).unwrap();
        assert!(!path.exists());
        assert!(load_from(&path).unwrap().is_empty());
    }

    #[test]
    fn missing_state_loads_as_empty() {
        let path = temporary_path("missing");
        assert!(load_from(&path).unwrap().is_empty());
    }

    #[test]
    fn workspace_matching_uses_name_for_named_workspaces() {
        let record = HiddenWindow {
            window_id: 1,
            workspace_id: 9,
            workspace_name: Some("code".to_owned()),
        };

        assert!(was_in_workspace(&record, &workspace(Some("code"), 2)));
        assert!(!was_in_workspace(&record, &workspace(Some("browser"), 2)));
        assert!(!was_in_workspace(&record, &workspace(None, 9)));
    }

    #[test]
    fn workspace_matching_uses_id_for_unnamed_workspaces() {
        let record = HiddenWindow {
            window_id: 1,
            workspace_id: 5,
            workspace_name: None,
        };

        assert!(was_in_workspace(&record, &workspace(None, 5)));
        assert!(!was_in_workspace(&record, &workspace(None, 6)));
        assert!(!was_in_workspace(&record, &workspace(Some("code"), 5)));
    }
}
