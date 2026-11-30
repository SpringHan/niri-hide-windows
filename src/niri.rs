use std::process::Command;

use serde::Deserialize;
use serde::de::DeserializeOwned;

/// Named workspace used as the holding area for hidden windows.
pub const STASH_WORKSPACE: &str = "stash";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Window {
    pub id: u64,
    pub title: String,
    pub workspace_id: u64,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Workspace {
    pub id: u64,
    pub idx: u32,
    pub name: Option<String>,
    #[serde(default)]
    pub is_focused: bool,
}

impl Workspace {
    /// Workspace references are indexes or names, never workspace IDs.
    pub fn reference(&self) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => self.idx.to_string(),
        }
    }
}

pub fn windows() -> Result<Vec<Window>, String> {
    json(&["-j", "windows"])
}

pub fn workspaces() -> Result<Vec<Workspace>, String> {
    json(&["-j", "workspaces"])
}

/// `niri` prints `null` instead of an object when nothing is focused.
pub fn focused_window() -> Result<Option<Window>, String> {
    json(&["-j", "focused-window"])
}

pub fn focused_workspace(workspaces: &[Workspace]) -> Result<&Workspace, String> {
    workspaces
        .iter()
        .find(|workspace| workspace.is_focused)
        .ok_or_else(|| "niri did not report a focused workspace".to_owned())
}

pub fn move_window_to_workspace(
    window_id: u64,
    reference: &str,
    focus: bool,
) -> Result<(), String> {
    let window_id = window_id.to_string();
    let focus = if focus { "true" } else { "false" };
    run(&[
        "action",
        "move-window-to-workspace",
        "--window-id",
        &window_id,
        "--focus",
        focus,
        reference,
    ])?;
    Ok(())
}

pub fn focus_window(window_id: u64) -> Result<(), String> {
    let window_id = window_id.to_string();
    run(&["action", "focus-window", "--id", &window_id])?;
    Ok(())
}

fn json<T: DeserializeOwned>(args: &[&str]) -> Result<T, String> {
    let output = run(args)?;
    serde_json::from_str(&output)
        .map_err(|error| format!("cannot parse `niri msg {}` output: {error}", args.join(" ")))
}

fn run(args: &[&str]) -> Result<String, String> {
    let output = Command::new("niri")
        .arg("msg")
        .args(args)
        .output()
        .map_err(|error| format!("failed to run niri: {error}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = if stderr.trim().is_empty() {
            stdout.trim()
        } else {
            stderr.trim()
        };
        if detail.is_empty() {
            return Err(format!(
                "`niri msg {}` failed with {}",
                args.join(" "),
                output.status
            ));
        }
        return Err(format!("`niri msg {}` failed: {detail}", args.join(" ")));
    }

    String::from_utf8(output.stdout)
        .map_err(|error| format!("niri returned invalid UTF-8: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_reference_prefers_name_and_falls_back_to_index() {
        let named = Workspace {
            id: 1,
            idx: 1,
            name: Some("code".to_owned()),
            is_focused: true,
        };
        let unnamed = Workspace {
            id: 5,
            idx: 5,
            name: None,
            is_focused: false,
        };

        assert_eq!(named.reference(), "code");
        assert_eq!(unnamed.reference(), "5");
    }

    #[test]
    fn parses_window_and_workspace_json() {
        let window: Window = serde_json::from_str(
            r#"{"id":7,"title":"terminal","app_id":"kitty","workspace_id":3}"#,
        )
        .unwrap();
        assert_eq!(window.id, 7);
        assert_eq!(window.workspace_id, 3);

        let workspace: Workspace =
            serde_json::from_str(r#"{"id":4,"idx":4,"name":"stash","is_focused":false}"#).unwrap();
        assert_eq!(workspace.name.as_deref(), Some("stash"));
    }
}
