# `ide` — the native frontend

OpenIDEA's frontend, rewritten in Rust with [GPUI](https://gpui.rs). This is the
replacement for the React/CodeMirror workbench in `src/`. It is a normal crate
in the workspace and runs as `openidea-gpui`.

## Status

Foundation milestone. What is wired up today:

- The Islands shell from `DESIGN.md`: frame, title bar, left/right/bottom tool
  window stripes, island panels, editor island and status bar, in Islands Light
  and Islands Dark (`src/styles/tokens.css` is the source of truth).
- Project tree backed by `ide-vfs` (`read_dir`, `load_text`), expand/collapse and
  opening files into read-only editor tabs.
- Actions and key bindings for tool windows, tab switching, closing tabs and
  theme switching; text shortcuts in the welcome screen follow the host OS.
- Unit tests for the pure workbench model (`cargo test -p ide`).

Not here yet, in rough order of migration: an editable text editor, Search
Everywhere, LSP, VCS, terminal, run/debug, settings, dialogs, i18n, and the rest
of the feature inventory in `src/features/index.ts`.

## Run

```sh
pnpm dev:gpui [project]      # builds on first run; dark theme by default
pnpm dev:gpui --theme light
pnpm dev:gpui --no-build     # start the last build immediately
pnpm build:gpui --release    # build without launching
```

`pnpm dev:gpui --help` lists the flags. Without a project directory the current
one is used. The equivalent direct commands are `cargo run -p ide -- <project>`
and `OPENIDEA_GPUI_THEME=light cargo run -p ide -- .`.

### Alongside the Tauri app

`pnpm dev:gpui` is separate from `pnpm tauri dev` / `pnpm dev:app`: it starts no
Vite server, claims no Tauri dev session and opens no ports, so both versions can
run at once in two terminals:

```sh
pnpm dev:app
pnpm dev:gpui .
```

Both windows have their own identity (`app_id` `openidea-gpui`, title
"OpenIDEA GPUI"), and the GPUI frontend only reads project files and writes no
settings yet, so it cannot disturb the Tauri app's state. They share Cargo's
target directory: while Tauri is compiling, `cargo run` waits for the lock,
`--no-build` starts the previous GPUI build instead.

Linux uses the Wayland backend. `x11` is left off the `gpui_platform` features
because the host needs `libxkbcommon-x11`; enable it in `Cargo.toml` where that
library is installed. A debug build takes a few minutes the first time.

## Why this is staged

The frontend being replaced is about 920k lines across ~4,000 files
(`src/features` alone is ~691k lines, the CodeMirror editor ~146k). It cannot be
ported in one change, and an editor cannot be replaced by a widget wrapper. The
crate therefore grows one vertical slice at a time, while the Tauri app keeps
shipping; both binaries can run side by side.

## Architecture

The GPUI app calls the UI-agnostic backend crates in-process. There is no Tauri
IPC and no webview in the path.

| File             | Responsibility                                                              |
| ---------------- | --------------------------------------------------------------------------- |
| `src/main.rs`    | Startup, window, key bindings, action dispatch                              |
| `src/actions.rs` | User-invocable action ids (one per command, same names as the web frontend) |
| `src/state.rs`   | `Workbench` model: tree, tabs, tool windows, theme; the only backend caller |
| `src/theme.rs`   | Design tokens from `src/styles/tokens.css`, one `Theme` per mode            |
| `src/shell.rs`   | The workbench view (title bar, stripes, islands, editor, status bar)        |

Next structural step is splitting `shell.rs` into `workbench/`,
`toolwindows/` and `editor/` once a second real tool window exists, so the
split follows working components instead of empty modules.

Backend access starts with `ide-vfs` so the first slice has no async runtime.
When the editor and project opening need settings, indexes and language servers,
`Workbench` is constructed with an `ide_host::Host` (one `Host` per process,
one `Project` per window). Its `EventSink` maps to a GPUI channel, exactly like
`src-tauri` maps it to Tauri events today. Commands stay direct Rust calls.

## Migration map

Targets are modules under `crates/ide/src/`; "port" means rewrite against the
GPUI element model, not translate the DOM.

| From (`src/`)                                            | To                              | Notes                                                                         |
| -------------------------------------------------------- | ------------------------------- | ----------------------------------------------------------------------------- |
| `styles/tokens.css`, `ui/icons.tsx`                      | `theme.rs`, `ui/icons.rs`       | Tokens first; icons become GPUI SVG paths (`ui/icons.tsx` is the catalogue)   |
| `ui/`                                                    | `ui/`                           | Button, input, list, popup, tabs, scrollbar, tooltip — one primitive each     |
| `platform/keymaps/`, `platform/actions`                  | `actions.rs`, `keymaps.rs`      | Action ids stay stable; bindings per platform in one table                    |
| `platform/ipc.ts`, `platform/*` stores                   | backend crates directly         | No IPC layer; events arrive through the `Host` sink                           |
| `workbench/Workbench.tsx`                                | `shell.rs` → `workbench/`       | Layout and island geometry                                                    |
| `workbench/toolwindows/`                                 | `toolwindows/`                  | Stripe, header, content host, side/bottom sizing                              |
| `features/project-tree`                                  | `toolwindows/project.rs`        | Uses `ide-vfs` + `ide-workspace` roots                                        |
| `features/search`                                        | `search/`                       | Search Everywhere, Find in Files, replace                                     |
| `editor/`                                                | `editor/`                       | Biggest risk: see below                                                       |
| `features/vcs`, `features/github`                        | `toolwindows/commit.rs`, `vcs/` | Diff view is an editor consumer                                               |
| `features/terminal`, `features/run`, `features/debugger` | `terminal/`, `run/`, `debug/`   | Process/terminal events already exist in `ide-terminal`, `ide-run`, `ide-dap` |
| `features/database`, `notebook`, `plots`, `http-client`  | `toolwindows/`, `viewers/`      | Webview-based viewers need native replacements or a deliberate exception      |
| `features/settings`, `locales/`                          | `settings/`, `locales/`         | Persisted through `ide-workspace`; text catalog enforced like the web app     |
| `features/remote-dev`, `ssh`, `deployment`               | `remote/`                       | Same backend services, GPUI dialogs instead of web modals                     |
| `phone/`                                                 | `phone/`                        | Pairing UI; protocol lives in `ide-host::phones`                              |

## Editor decision

The editor is the critical path, so it gets its own milestone and a written
decision before code:

1. **GPUI-native editor (recommended).** Start read-only with virtualized lines
   and `ide-syntax` highlighting, then cursor/selection, IME, undo and saving,
   then LSP features from `ide-host`. This keeps one UI toolkit and one event
   loop. It is also the largest single piece of work.
2. **Embed CodeMirror in a webview.** Fastest to feature parity, but keeps the
   webview and the JS toolchain the rewrite is meant to remove; only acceptable
   as a temporary exception for one viewer.
3. **Reuse Zed's `editor`/`text` crates.** Evaluate licensing and API stability
   against GPUI 0.3; only take it if it does not fork into a second framework.

No selection is made here; the current slice is a read-only preview so the shell
can be judged before that investment.

## Milestones

0. Shell + project tree + read-only preview (this crate today).
1. Search Everywhere / Go to File, open-recent, command palette; keyboard focus
   between tool windows and editor.
2. Editable editor: buffer, cursor, selection, undo, save, dirty tabs, encoding.
3. Code intelligence through `ide-host`: diagnostics, hover, completion, go to
   definition, usages, syntax highlighting from `ide-syntax`.
4. Commit tool window with diff, then terminal, run and debug.
5. Remaining feature groups, settings/keymap persistence, i18n catalog,
   accessibility, and theme parity for every shipped theme.

## Evidence

```sh
cargo check -p ide
cargo test -p ide
cargo clippy -p ide --all-targets -- -D warnings
cargo build -p ide
cargo run -p ide -- crates/ide
```

For UI changes, follow `.agents/skills/verify` and attach before/after captures
at the same window size in every theme touched. Do not commit screenshots.
