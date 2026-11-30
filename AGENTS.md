# Niri-Hide-Windows

## Introduction

The project is used to hide/restore windows in `niri-wm` by moving the window into/out from `stash` workpace.

## Technology Stack

1. Language: `Rust`
2. Necessary Depedencies: `clap`

## Documents

1. `docs/ARCHITECTURE.md`: The architecture doc of the project for LLMs.
2. `docs/PROJECT_BRIEF.md`: The initial design target doc, only read the file with my order.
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
7. When you're trying to compile Rust project, **never** build the debug & release target in the same time.
