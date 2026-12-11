//! User-invocable commands. Every one is also reachable from the keyboard; the
//! bindings live in `main.rs` and follow the IDEA keymap where the web
//! frontend already had one.

use gpui::actions;

actions!(
    ide,
    [
        Quit,
        ToggleProject,
        ToggleCommit,
        ToggleDatabase,
        ToggleRun,
        ToggleDebug,
        ToggleTerminal,
        ToggleProblems,
        ToggleTheme,
        CloseActiveTab,
        NextTab,
        PreviousTab,
        SearchEverywhere,
        GoToFile,
        SaveAll,
    ]
);
