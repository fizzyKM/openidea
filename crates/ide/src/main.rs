//! OpenIDEA's native frontend.
//!
//! This is the GPUI replacement for the React workbench in `src/`. It runs in
//! the same process as the backend crates, so commands are direct Rust calls
//! instead of Tauri IPC (see `README.md` for the porting order).

mod actions;
mod shell;
mod state;
mod theme;

use actions::{
    CloseActiveTab, GoToFile, NextTab, PreviousTab, Quit, SaveAll, SearchEverywhere, ToggleCommit, ToggleDatabase,
    ToggleDebug, ToggleProblems, ToggleProject, ToggleRun, ToggleTerminal, ToggleTheme,
};
use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, KeyBinding, QuitMode, Render, TaskExt, TitlebarOptions,
    Window, WindowBounds, WindowOptions, px, size,
};
use state::Workbench;
use std::path::PathBuf;

fn main() {
    let root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed).run(move |cx: &mut App| {
        let workbench = cx.new(|_| Workbench::new(root.clone()));
        bind_actions(cx, workbench.clone());

        let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(900.0), px(560.0))),
                // A separate identity from the Tauri app: desktop environments keep
                // the two windows in one group only if they share an app id, and the
                // GPUI build is a different application until the port replaces it.
                app_id: Some("openidea-gpui".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("OpenIDEA GPUI".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                ..Default::default()
            },
            move |_, _| workbench.clone(),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

impl Render for Workbench {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_shell(cx)
    }
}

fn bind_actions(cx: &mut App, workbench: Entity<Workbench>) {
    fn key<A: gpui::Action>(cx: &App, keystrokes: &str, action: A) -> KeyBinding {
        KeyBinding::load(keystrokes, Box::new(action), None, false, None, cx)
            .unwrap_or_else(|e| panic!("invalid keystroke {keystrokes:?}: {e}"))
    }

    cx.bind_keys([
        key(cx, "secondary-q", Quit),
        key(cx, "secondary-1", ToggleProject),
        key(cx, "secondary-2", ToggleCommit),
        key(cx, "secondary-3", ToggleDatabase),
        key(cx, "secondary-4", ToggleRun),
        key(cx, "secondary-5", ToggleDebug),
        key(cx, "secondary-6", ToggleTerminal),
        key(cx, "secondary-7", ToggleProblems),
        key(cx, "secondary-w", CloseActiveTab),
        key(cx, "ctrl-tab", NextTab),
        key(cx, "ctrl-shift-tab", PreviousTab),
        key(cx, "secondary-shift-o", GoToFile),
        key(cx, "secondary-shift-l", ToggleTheme),
        key(cx, "secondary-s", SaveAll),
        key(cx, "secondary-shift-a", SearchEverywhere),
    ]);

    cx.on_action(|_: &Quit, cx: &mut App| cx.quit());

    macro_rules! bind {
        ($action:ty, $method:ident) => {{
            let handle = workbench.clone();
            cx.on_action(move |action: &$action, cx: &mut App| {
                handle.update(cx, |this, cx| this.$method(action, cx));
            });
        }};
    }

    bind!(ToggleProject, handle_toggle_project);
    bind!(ToggleCommit, handle_toggle_commit);
    bind!(ToggleDatabase, handle_toggle_database);
    bind!(ToggleRun, handle_toggle_run);
    bind!(ToggleDebug, handle_toggle_debug);
    bind!(ToggleTerminal, handle_toggle_terminal);
    bind!(ToggleProblems, handle_toggle_problems);
    bind!(ToggleTheme, handle_toggle_theme);
    bind!(CloseActiveTab, handle_close_tab);
    bind!(NextTab, handle_next_tab);
    bind!(PreviousTab, handle_previous_tab);
    bind!(SearchEverywhere, handle_search);
    bind!(GoToFile, handle_goto_file);
    bind!(SaveAll, handle_save_all);
}
