//! The Islands workbench: title bar, tool window stripes and islands around
//! the editor, and the status bar. Deliberately built from `div` + tokens, not
//! a one-off design; the React primitives in `src/ui/` are the parities to port.

use crate::actions::{
    CloseActiveTab, GoToFile, NextTab, PreviousTab, SaveAll, SearchEverywhere, ToggleCommit, ToggleDatabase,
    ToggleDebug, ToggleProblems, ToggleProject, ToggleRun, ToggleTerminal, ToggleTheme,
};
use crate::state::{OpenFile, ToolWindowId, ToolWindowSide, Workbench};
use crate::theme::Theme;
use gpui::prelude::*;
use gpui::{Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};

const UI_FONT: &str = "Inter";
const CODE_FONT: &str = "JetBrains Mono";
const TITLEBAR_HEIGHT: f32 = 40.0;
const STATUS_HEIGHT: f32 = 32.0;
const STRIPE_WIDTH: f32 = 58.0;
const SIDE_WIDTH: f32 = 280.0;
const BOTTOM_HEIGHT: f32 = 220.0;
const ISLAND_GAP: f32 = 6.0;
const ISLAND_RADIUS: f32 = 10.0;
const ROW_HEIGHT: f32 = 24.0;

fn chip(theme: &Theme, label: impl Into<SharedString>) -> impl IntoElement {
    let label: SharedString = label.into();
    div()
        .h(px(22.0))
        .px(px(6.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .rounded(px(6.0))
        .text_size(px(12.0))
        .text_color(theme.ink_secondary)
        .child(label)
}

fn island(theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .bg(theme.island)
        .rounded(px(ISLAND_RADIUS))
        .border_1()
        .border_color(theme.border)
        .overflow_hidden()
}

fn panel_header(theme: &Theme, title: &'static str) -> impl IntoElement {
    div()
        .h(px(40.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(theme.border)
        .text_size(px(13.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme.ink)
        .child(title)
        .child(div().text_size(px(12.0)).font_weight(FontWeight::NORMAL).text_color(theme.ink_faint).child("⋯"))
}

impl Workbench {
    pub fn render_shell(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(self.theme.frame)
            .text_color(self.theme.ink)
            .font_family(UI_FONT)
            .text_size(px(13.0))
            .child(self.render_titlebar(cx))
            .child(self.render_body(cx))
            .child(self.render_statusbar())
    }

    fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let project = self.project_name.clone();
        let branch = "main".to_string();
        div()
            .h(px(TITLEBAR_HEIGHT))
            .w_full()
            .px(px(10.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div().flex().items_center().gap(px(8.0)).font_weight(FontWeight::BOLD).child("OpenIDEA").child(
                    div()
                        .px(px(5.0))
                        .py(px(1.0))
                        .rounded(px(4.0))
                        .bg(self.theme.selection_inactive)
                        .text_size(px(10.0))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(self.theme.ink_muted)
                        .child("GPUI"),
                ),
            )
            .child(chip(&self.theme, project))
            .child(chip(&self.theme, format!("⑂ {branch}")))
            .child(
                div().flex_1().flex().justify_center().child(
                    div()
                        .id("search-everywhere")
                        .h(px(26.0))
                        .w(px(280.0))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(self.theme.border_button)
                        .bg(self.theme.elevated)
                        .text_size(px(12.0))
                        .text_color(self.theme.ink_muted)
                        .cursor_pointer()
                        .hover({
                            let selection = self.theme.selection;
                            move |s| s.bg(selection)
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.search_open = true;
                            this.set_message("Search Everywhere is not ported yet");
                            cx.notify();
                        }))
                        .child("Search Everywhere")
                        .child("⇧⇧"),
                ),
            )
            .child(chip(&self.theme, "Save All"))
            .child(chip(&self.theme, "Run"))
            .child(chip(&self.theme, "Debug"))
    }

    fn render_body(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let left_panel = self.panel_for(ToolWindowSide::Left);
        let right_panel = self.panel_for(ToolWindowSide::Right);
        let bottom_panel = self.panel_for(ToolWindowSide::Bottom);
        div()
            .flex_1()
            .w_full()
            .flex()
            .gap(px(ISLAND_GAP))
            .px(px(ISLAND_GAP))
            .py(px(ISLAND_GAP))
            .child(self.render_stripe(ToolWindowSide::Left, cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .gap(px(ISLAND_GAP))
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .flex_col()
                            .gap(px(ISLAND_GAP))
                            .child(self.render_editor(cx))
                            .when_some(bottom_panel, |body, id| body.child(self.render_panel(id, cx))),
                    )
                    .when_some(left_panel, |body, id| body.child(self.render_side_panel(id, ToolWindowSide::Left, cx)))
                    .when_some(right_panel, |body, id| {
                        body.child(self.render_side_panel(id, ToolWindowSide::Right, cx))
                    }),
            )
            .child(self.render_stripe(ToolWindowSide::Right, cx))
    }

    fn render_stripe(&self, side: ToolWindowSide, cx: &mut Context<Self>) -> impl IntoElement {
        let ids: Vec<ToolWindowId> = ToolWindowId::ALL.iter().copied().filter(|id| id.side() == side).collect();
        let mut stripe = div().w(px(STRIPE_WIDTH)).h_full().flex().flex_col().items_center().py(px(5.0)).gap(px(5.0));
        for id in ids {
            stripe = stripe.child(self.render_stripe_button(id, cx));
        }
        stripe
    }

    fn render_stripe_button(&self, id: ToolWindowId, cx: &mut Context<Self>) -> impl IntoElement {
        let active = self.is_active(id);
        let hover = self.theme.hover;
        div()
            .id(("stripe", id as usize))
            .w_full()
            .h(px(50.0))
            .mx(px(5.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .when(active, |el| el.bg(self.theme.accent).text_color(self.theme.accent_text))
            .when(!active, |el| el.text_color(self.theme.ink_muted).hover(move |s| s.bg(hover)))
            .text_size(px(11.0))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_tool_window(id);
                cx.notify();
            }))
            .child(id.label())
    }

    fn render_side_panel(&self, id: ToolWindowId, _side: ToolWindowSide, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(SIDE_WIDTH)).h_full().flex().flex_col().child(
            island(&self.theme).size_full().child(panel_header(&self.theme, id.label())).child(
                if id == ToolWindowId::Project {
                    self.render_tree(cx).into_any_element()
                } else {
                    self.render_placeholder(id).into_any_element()
                },
            ),
        )
    }

    fn render_panel(&self, id: ToolWindowId, _cx: &mut Context<Self>) -> impl IntoElement {
        island(&self.theme)
            .w_full()
            .h(px(BOTTOM_HEIGHT))
            .child(panel_header(&self.theme, id.label()))
            .child(self.render_placeholder(id))
    }

    fn render_placeholder(&self, id: ToolWindowId) -> gpui::Div {
        let (title, detail) = match id {
            ToolWindowId::Project => ("Project", ""),
            ToolWindowId::Commit => ("No changes to commit", "Changed files appear here."),
            ToolWindowId::Database => ("No data sources", "Database connections appear here."),
            ToolWindowId::Run => ("No run configurations", "Configurations detected from the project appear here."),
            ToolWindowId::Debug => ("No debug configurations", "Run configurations that can be debugged appear here."),
            ToolWindowId::Terminal => ("Terminal", "The integrated terminal is not ported yet."),
            ToolWindowId::Problems => ("No problems", "Diagnostics from the index and language servers appear here."),
        };
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .p(px(16.0))
            .text_color(self.theme.ink_muted)
            .child(div().font_weight(FontWeight::BOLD).text_color(self.theme.ink_secondary).child(title))
            .when(!detail.is_empty(), |el| el.child(detail))
    }

    fn render_tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.theme.hover;
        div().id("project-tree").flex_1().flex().flex_col().py(px(4.0)).overflow_y_scroll().children(
            self.nodes.iter().enumerate().map(|(index, node)| {
                let indent = px(8.0 + node.depth as f32 * 12.0);
                let chevron = if node.is_dir { if node.expanded { "▾" } else { "▸" } } else { " " };
                let color = if node.hidden || node.ignored {
                    self.theme.ink_faint
                } else if node.is_dir {
                    self.theme.ink
                } else {
                    self.theme.ink_secondary
                };
                div()
                    .id(("tree-row", index))
                    .h(px(ROW_HEIGHT))
                    .w_full()
                    .pl(indent)
                    .pr(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .text_color(color)
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.activate_node(index);
                        cx.notify();
                    }))
                    .child(chevron)
                    .child(node.name.clone())
            }),
        )
    }

    fn render_editor(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex_1().w_full().flex().flex_col().child(
            island(&self.theme).size_full().child(self.render_tabs(cx)).child(
                if let Some(file) = self.active_open_file() {
                    self.render_code(file).into_any_element()
                } else {
                    self.render_welcome().into_any_element()
                },
            ),
        )
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.theme.hover;
        div()
            .h(px(38.0))
            .w_full()
            .px(px(6.0))
            .flex()
            .items_end()
            .gap(px(2.0))
            .border_b_1()
            .border_color(self.theme.border)
            .children(self.open_files.iter().enumerate().map(|(index, file)| {
                let active = self.active_file == Some(index);
                div()
                    .id(("tab", index))
                    .h(px(28.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .when(active, |el| {
                        el.bg(self.theme.elevated)
                            .border_1()
                            .border_color(self.theme.border_button)
                            .text_color(self.theme.ink)
                    })
                    .when(!active, |el| el.text_color(self.theme.ink_secondary).hover(move |s| s.bg(hover)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_file = Some(index);
                        cx.notify();
                    }))
                    .child(file.name.clone())
            }))
    }

    fn render_code(&self, file: &OpenFile) -> impl IntoElement {
        let lines: Vec<String> = file
            .text
            .lines()
            .take(2_000)
            .enumerate()
            .map(|(index, line)| format!("{:>5}  {}", index + 1, line))
            .collect();
        div()
            .id("editor-scroll")
            .flex_1()
            .flex()
            .flex_col()
            .p(px(8.0))
            .overflow_y_scroll()
            .font_family(CODE_FONT)
            .text_size(px(13.0))
            .line_height(px(22.0))
            .text_color(self.theme.ink)
            .children(lines.into_iter().map(|line| div().h(px(22.0)).child(line)))
            .when(file.truncated, |el| {
                el.child(
                    div()
                        .pt(px(8.0))
                        .text_color(self.theme.warning)
                        .child("Preview truncated; use the Tauri frontend for the complete file."),
                )
            })
    }

    fn render_welcome(&self) -> impl IntoElement {
        const M: &str = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl+" };
        const SHIFT: &str = if cfg!(target_os = "macos") { "⇧" } else { "Shift+" };
        const CTRL: &str = if cfg!(target_os = "macos") { "⌃" } else { "Ctrl+" };
        let hints = [
            ("Project", format!("{M}1")),
            ("Next tab", format!("{CTRL}Tab")),
            ("Close tab", format!("{M}W")),
            ("Toggle theme", format!("{M}{SHIFT}L")),
        ];
        div().flex_1().flex().items_center().justify_center().child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(self.theme.ink_strong)
                                .child("OpenIDEA"),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(self.theme.ink_muted)
                                .child("The IDE you know, rebuilt in Rust."),
                        ),
                )
                .child(div().flex().flex_col().gap(px(4.0)).children(hints.into_iter().map(|(label, keys)| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .text_size(px(12.0))
                        .child(div().w(px(160.0)).text_color(self.theme.ink_secondary).child(label))
                        .child(div().text_color(self.theme.ink_faint).font_family(CODE_FONT).child(keys))
                })))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(self.theme.ink_faint)
                        .child("Select a file in the Project tool window to open it."),
                ),
        )
    }

    fn render_statusbar(&self) -> impl IntoElement {
        let status = self.message.clone().unwrap_or_else(|| "Ready".to_string());
        let status_color = if self.message.is_some() { self.theme.warning } else { self.theme.ink_muted };
        div()
            .h(px(STATUS_HEIGHT))
            .w_full()
            .px(px(10.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .text_size(px(12.0))
            .text_color(self.theme.ink_muted)
            .child(div().flex().items_center().gap(px(4.0)).child("⑂").child("main"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(div().w(px(8.0)).h(px(8.0)).rounded(px(4.0)).bg(self.theme.success))
                    .child("No problems"),
            )
            .child(div().text_color(status_color).child(status))
            .child(div().flex_1())
            .child("UTF-8")
            .child("LF")
            .child(self.active_language().unwrap_or("Plain Text"))
            .child("Ln 1, Col 1")
            .child(concat!("OpenIDEA ", env!("CARGO_PKG_VERSION")))
    }
}

impl Workbench {
    pub fn handle_toggle_project(&mut self, _: &ToggleProject, cx: &mut Context<Self>) {
        self.toggle_tool_window(ToolWindowId::Project);
        cx.notify();
    }
    pub fn handle_toggle_commit(&mut self, _: &ToggleCommit, cx: &mut Context<Self>) {
        self.toggle_tool_window(ToolWindowId::Commit);
        cx.notify();
    }
    pub fn handle_toggle_database(&mut self, _: &ToggleDatabase, cx: &mut Context<Self>) {
        self.toggle_tool_window(ToolWindowId::Database);
        cx.notify();
    }
    pub fn handle_toggle_run(&mut self, _: &ToggleRun, cx: &mut Context<Self>) {
        self.toggle_tool_window(ToolWindowId::Run);
        cx.notify();
    }
    pub fn handle_toggle_debug(&mut self, _: &ToggleDebug, cx: &mut Context<Self>) {
        self.toggle_tool_window(ToolWindowId::Debug);
        cx.notify();
    }
    pub fn handle_toggle_terminal(&mut self, _: &ToggleTerminal, cx: &mut Context<Self>) {
        self.toggle_tool_window(ToolWindowId::Terminal);
        cx.notify();
    }
    pub fn handle_toggle_problems(&mut self, _: &ToggleProblems, cx: &mut Context<Self>) {
        self.toggle_tool_window(ToolWindowId::Problems);
        cx.notify();
    }
    pub fn handle_toggle_theme(&mut self, _: &ToggleTheme, cx: &mut Context<Self>) {
        self.toggle_theme();
        cx.notify();
    }
    pub fn handle_close_tab(&mut self, _: &CloseActiveTab, cx: &mut Context<Self>) {
        self.close_active_tab();
        cx.notify();
    }
    pub fn handle_next_tab(&mut self, _: &NextTab, cx: &mut Context<Self>) {
        self.next_tab();
        cx.notify();
    }
    pub fn handle_previous_tab(&mut self, _: &PreviousTab, cx: &mut Context<Self>) {
        self.previous_tab();
        cx.notify();
    }
    pub fn handle_search(&mut self, _: &SearchEverywhere, cx: &mut Context<Self>) {
        self.search_open = true;
        self.set_message("Search Everywhere is not ported yet");
        cx.notify();
    }
    pub fn handle_goto_file(&mut self, _: &GoToFile, cx: &mut Context<Self>) {
        self.set_message("Go to File is not ported yet");
        cx.notify();
    }
    pub fn handle_save_all(&mut self, _: &SaveAll, cx: &mut Context<Self>) {
        self.set_message("Nothing to save: the native editor is read-only so far");
        cx.notify();
    }
}
