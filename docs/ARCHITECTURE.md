# Architecture

## Purpose

`niri-hide-windows` hides and restores windows in niri by moving them between their
original workspace and a named workspace called `stash`. It runs only when invoked:
there is no daemon, no persistent process, and no `niri-ipc` dependency. The binary
shells out to `niri msg ...` for state and actions, and to `fuzzel` for the interactive
restore picker.

The Cargo package is named `niri-hide-window`; the binary is `niri-hide-windows`.

## Source layout

- `src/main.rs`: CLI definition, command implementations, restore ordering, fuzzel call.
- `src/niri.rs`: typed wrappers around `niri msg -j windows`, `workspaces`, `focused-window`,
  and the `move-window-to-workspace` action.
- `src/state.rs`: tracking records, workspace matching, and atomic state-file writes.
- `docs/ARCHITECTURE.md`: this document.
- `README.md`, `README.zh.md`: user-facing documentation.

## Commands

### `hide`

1. Read the focused window from `niri msg -j focused-window`; fail if none is focused.
2. Find its workspace in `niri msg -j workspaces`. Reject a window that is already in `stash`.
3. Append `{window_id, workspace_id, workspace_name}` to the tracking state, deduplicating
   by `window_id`.
4. Move the window with:

   ```text
   niri msg action move-window-to-workspace --window-id <id> --focus false stash
   ```

   `--window-id` avoids acting on a different window if focus changes between the query
   and the action. `--focus false` keeps the original workspace focused, which is required
   by the tool's contract.
5. If the move fails, remove the just-written record and report the niri error.

The record is written before the move deliberately. A crash between the two steps leaves
a record for a window that is not in stash; restore prunes it. Writing the record after
the move could hide a window without leaving any trace.

### `restore`

1. Read workspaces and windows, then determine the focused workspace. Reject restoring
   while `stash` itself is focused, since moving a window to the workspace it is already
   on would silently lose its tracking record.
2. Collect live windows whose `workspace_id` equals the `stash` workspace ID.
3. Load records and drop those whose windows are no longer in stash (also deduplicate).
4. If stash has no windows, print a message and exit successfully.
5. Build the fuzzel list:
   - tracked windows whose original workspace matches the current workspace, in hide order;
   - the `-------` separator only when both groups exist;
   - other tracked windows in hide order, then untracked stash windows.
6. Run `fuzzel --dmenu0 --index --no-sort --only-match` over NUL-separated titles.
7. Cancel or Escape exits without moving a window. Selecting `-------` does the same.
   Selecting a window moves it to the current workspace, explicitly focuses it, removes its
   record, and saves state. Pruning above may already have updated the tracking file before
   the picker appears.

`--dmenu0` is used because window titles can contain newlines; NUL separation keeps one
title per entry. `--index` maps the selection back to the generated entry, so duplicate
titles remain unambiguous. `--no-sort` preserves the required grouping.

### `restore-first`

1. Read workspaces and windows, reject a focused `stash`, and prune records to windows
   still in stash.
2. Select the last record whose original workspace matches the focused workspace, i.e. the
   newest window hidden from it. If none matches, select the last record in the tracking
   file.
3. Move and focus that window, remove its record, and save state. If the tracking file has
   no usable record, do nothing and exit successfully.

`move-window-to-workspace --focus true` only keeps the focus on the moved window if it was
already focused. A window coming out of stash is not focused, so both restore commands run
`focus-window` explicitly after the move.

## Tracking file

Path: `/tmp/niri-hide-windows`. It is a JSON array; an absent or empty file means that no
windows are tracked.

```json
[
  {
    "window_id": 5,
    "workspace_id": 1,
    "workspace_name": "code"
  }
]
```

- `workspace_name` is `null` for unnamed workspaces.
- Records are stored in hide order: oldest first, newest last. `restore-first` relies on
  this order and searches from the end.
- Writes go to a uniquely named temporary file in `/tmp` created with `create_new`, then
  rename over the target. Empty state removes the file. This avoids half-written files
  and following a symlink planted in the shared `/tmp` directory.
- Records are deduplicated by `window_id`.
- A record matters only while its window is in the stash workspace. If the window leaves
  stash or disappears, `restore` and `restore-first` prune the record.

## Workspace identity

`HiddenWindow` stores both the original workspace ID and name. Matching follows these
rules:

- Both workspaces are named: equal names mean the same workspace; names survive
  workspace renumbering.
- Both workspaces are unnamed: equal workspace IDs mean the same workspace.
- One is named and the other is not: they are different workspaces.

`niri msg` workspace references are indexes or names, never workspace IDs.
`Workspace::reference` returns the name when present and the index otherwise.

## Edge cases and constraints

- A workspace named `stash` must exist, or niri must be able to create it.
- Hiding a window that is already in stash is rejected.
- The interactive `restore` and `restore-first` reject a focused `stash`.
- Untracked windows in stash are still listed so they can be recovered.
- Errors go to stderr with exit status 1. Cancellation and no-op paths exit 0.
- There is no locking; concurrent invocations can overwrite each other's state updates.

## Dependencies

- `clap` with the `derive` feature for argument parsing.
- `serde` and `serde_json` for niri JSON and tracking state.
- External programs: `niri` and `fuzzel`.

## Build and test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```
