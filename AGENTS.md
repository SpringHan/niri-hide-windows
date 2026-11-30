# Niri-Hide-Windows

## Introduction

The project is used to hide/restore windows in `niri-wm` by moving the window into/out from `stash` workpace.

## Technology Stack

1. Language: `Rust`
2. Necessary Depedencies: `clap`

## Documents

1. `docs/ARCHITECTURE.md`: The architecture doc of the project for LLMs.
2. `README.md`: README file written in English.
3. `README.zh.md`: README file written in Chinese.

## Principles

**These are the rules you must follow**:

1. Whenever you modify the files in workspace, update `docs/ARCHITECTURE.md` instantly.
2. The `ARCHITECTURE.md` is written for LLMs, use fewer ASCII-art diagrams and more readable text.
3. Using English to write the comments in code and docs in `docs/` folder.
4. Only add new function when it's necessary, in order to make the code more readable.
5. You can get the git repository info, but **never** execute commands that can change git status without my order.
6. Keep comments concise and explain why the code does something rather than what it does, so they serve as a record of pitfalls and lessons learned.

## Details

首先必须注意的是：该项目不使用 `niri-ipc` 等依赖库，有对应操作的需求时，直接使用 `niri `提供的命令。也没有 daemon 进程，只在被调用时启动，运行当前命令后进程即结束。

### 隐藏窗口

当用户运行 `niri-hide-windows hide` 命令时，执行隐藏窗口的行为。具体实现是使用 niri 命令将 focused-window 移动到 `stash` workspace 下。该过程中要注意：
1. 当前 workspace 还是保持不变，不要改到 stash 工作区。
2. 移动前，记录将当前窗口的部分信息：该窗口 id, “隐藏”前所处的工作区。将该内容存储到 `/tmp/niri-hide-windows` 文件下。该文件的格式由你决定。

### 恢复窗口

- 当用户运行 `niri-hide-windows restore` 时，读取 `/tmp/niri-hide-windows` 文件，然后使用 `fuzzel` 程序列出所有在 `stash` 工作区的窗口（展示其窗口标题），然后根据用户的选择将该窗口移动到当前工作区，然后将该窗口的信息从 `/tmp/niri-hide-windows/` 里删除。
  对于 fuzzel 的显示，要注意：
  1. “隐藏”前属于当前工作区的窗口排在上面，方便用户选择。
  2. 将“隐藏”前属于当前工作区的窗口和其它窗口间用 `-------` 隔开，方便用户查看。如果没有属于当前工作区的，就不用分隔。
  3. 如果用户选择了分隔符，后续的操作就终止。

- 当用户运行 `niri-hide-windows restore-first` 时，将“隐藏”前属于当前工作区的，在 `/tmp/niri-hide-windows` 中排在最前面的窗口移动到当前窗口，然后将其从 `/tmp/niri-hide-windows` 中删除。如果没有，就什么都不做。

### 补充声明

由于该项目处于规划阶段，因此可能有还没决定好的点。但核心要求很简单：只追踪进入到 `stash` 工作区的窗口；如果其从 `stash` 中离开了，就不管它了。以讨个巧的方式实现“隐藏”和“恢复”窗口。
