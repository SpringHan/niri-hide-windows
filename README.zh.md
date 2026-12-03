# Niri-Hide-Windows

[English](./README.md) | 中文文档

通过将窗口移动到名为 `stash` 的工作区，在 [niri](https://github.com/YaLTeR/niri) 中隐藏窗口；
恢复时使用 `fuzzel` 选择窗口，`restore-first` 则会直接恢复当前工作区最新隐藏的窗口（如果
没有，则恢复追踪文件中最下面的窗口）。

本工具没有 daemon 进程，每次调用通过 `niri msg ...` 与 niri 通信，调用结束后即退出。
两次调用之间只保留一个很小的追踪文件。

## 依赖

- niri，并且存在一个名为 `stash` 的工作区。例如在 niri 配置中加入：

  ```kdl
  workspace "stash"
  ```

- `fuzzel`（用于 `restore`）。

## 安装

```sh
cargo install --path .
```

Cargo 包名为 `niri-hide-window`，安装后的可执行文件名为 `niri-hide-windows`。

## 用法

```sh
niri-hide-windows hide
niri-hide-windows restore
niri-hide-windows restore-first
```

### `hide`

将当前焦点窗口移动到 `stash` 工作区，并保持当前工作区不变。移动之前，窗口 ID 和它原先
所在的工作区会先被记录到 `/tmp/niri-hide-windows`。

### `restore`

使用 `fuzzel` 列出 `stash` 中当前所有窗口。原先属于当前工作区的窗口排在最前面，并通过
`-------` 与其它窗口分隔。选中分隔符会取消操作。选中的窗口会被移回当前工作区并立即获得
焦点，随后从追踪文件中删除。

### `restore-first`

不显示选择界面，直接恢复并聚焦当前工作区中最新隐藏的、仍然存在于 `stash` 的窗口。如果
没有任何窗口原本来自当前工作区，则恢复追踪文件中最下面的窗口。只有在没有可用的追踪记录
时，才什么都不做。

## 追踪文件

隐藏的窗口记录在 `/tmp/niri-hide-windows` 中，格式为 JSON。没有记录时会删除该文件。
已经离开 `stash` 的窗口，其记录会在下次运行 `restore` 或 `restore-first` 时自动清理。

## niri 快捷键示例

```kdl
Mod+Shift+H { spawn "niri-hide-windows" "hide"; }
Mod+Shift+R { spawn "niri-hide-windows" "restore"; }
Mod+Shift+1 { spawn "niri-hide-windows" "restore-first"; }
```

## 开发

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```
