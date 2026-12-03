# Niri-Hide-Windows

English | [中文文档](./README.zh.md)

Hide and restore windows in [niri](https://github.com/YaLTeR/niri) by moving them to a
named `stash` workspace. Restoring is a `fuzzel` picker; `restore-first` brings back the
newest window hidden from the current workspace, falling back to the newest tracked window,
without any UI.

The tool has no daemon and talks to niri by running `niri msg ...`. Between invocations it
keeps only a small tracking file.

## Requirements

- niri with a workspace named `stash`. For example, add this to your niri config:

  ```kdl
  workspace "stash"
  ```

- `fuzzel` for `restore`.

## Install

```sh
cargo install --path .
```

The Cargo package is named `niri-hide-window`; the installed binary is
`niri-hide-windows`.

## Usage

```sh
niri-hide-windows hide
niri-hide-windows restore
niri-hide-windows restore-first
```

### `hide`

Moves the focused window to `stash` and keeps the current workspace focused. The window's
ID and original workspace are recorded in `/tmp/niri-hide-windows` first.

### `restore`

Lists every window currently in `stash` with `fuzzel`. Windows that were hidden from the
current workspace appear first, separated from the rest by `-------`. Selecting the
separator cancels the operation. The chosen window is moved back to the current workspace,
focused, and removed from the tracking file.

### `restore-first`

Restores and focuses the newest tracked window that was hidden from the current workspace,
without showing a picker. If no tracked window came from the current workspace, it restores
the newest tracked window instead. Does nothing only when there are no tracked windows.

## Tracking

Hidden windows are tracked in `/tmp/niri-hide-windows` as JSON. The file is removed when
nothing is tracked. Records for windows that have left `stash` are pruned the next time you
run `restore` or `restore-first`.

## Niri keybindings

```kdl
Mod+Shift+H { spawn "niri-hide-windows" "hide"; }
Mod+Shift+R { spawn "niri-hide-windows" "restore"; }
Mod+Shift+1 { spawn "niri-hide-windows" "restore-first"; }
```

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```
