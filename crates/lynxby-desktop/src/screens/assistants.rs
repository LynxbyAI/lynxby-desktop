//! The home page: a welcome, what this account has, the assistants to open
//! and the conversations to pick up again.

use gpui::prelude::FluentBuilder;
use gpui::*;
use lynxby_client::types::Assistant;

use crate::app::{LynxbyApp, Notice};
use crate::i18n::{t, tf, translate};
use crate::icons::icon;
use crate::theme;
use crate::widgets;

/// `compact` is the page in a narrow window: its figures go two to a row.
pub fn render(app: &LynxbyApp, compact: bool, cx: &mut Context<LynxbyApp>) -> Div {
    let notice = match app.notice() {
        Some(Notice::Error(message)) => Some(widgets::error_box(message.clone())),
        Some(Notice::Info(message)) => Some(widgets::info_box(message.clone())),
        None => None,
    };

    div().flex_1().min_w_0().h_full().child(
        div()
            .id("home-scroll")
            .track_scroll(&app.home_scroll)
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .w_full()
                    .max_w(px(1280.))
                    .mx_auto()
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .children(notice)
                    .child(head(app, cx))
                    .child(figures(app, compact))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap_5()
                            .child(assistants(app, cx))
                            .child(recent(app, cx)),
                    )
                    .child(tools(app)),
            ),
    )
}

/// The page's heading, as the web's start page has it: who is signed in, and
/// one button to the assistant they last talked to.
fn head(app: &LynxbyApp, cx: &mut Context<LynxbyApp>) -> Div {
    let greeting = match app.me() {
        Some(me) => tf("Welcome back, {name}", &[("name", &me.display_name())]),
        None => "Lynxby".to_string(),
    };

    let last_used = app
        .conversations()
        .first()
        .and_then(|conversation| find(app, conversation.assistant_id))
        .or_else(|| app.assistants().first())
        .cloned();

    div()
        .pb_4()
        .flex()
        .items_center()
        .gap_4()
        .border_b_1()
        .border_color(theme::border())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .font_family(theme::DISPLAY)
                        .font_weight(theme::SEMIBOLD)
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .child(greeting),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme::text_muted())
                        .child(t("How can I help you today?")),
                ),
        )
        .children(last_used.map(|assistant| {
            let id = assistant.id;

            widgets::primary_button(
                "ask",
                tf("Ask {assistant}", &[("assistant", &assistant.name)]),
            )
            .flex_shrink_0()
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if let Some(assistant) = find(this, id).cloned() {
                    this.open_assistant(assistant, window, cx);
                }
            }))
        }))
}

fn find(app: &LynxbyApp, id: i64) -> Option<&Assistant> {
    app.assistants().iter().find(|assistant| assistant.id == id)
}

fn figures(app: &LynxbyApp, compact: bool) -> Div {
    let figure = |glyph: &'static str, value: usize, label: &'static str| {
        div()
            .flex_grow()
            .flex_shrink()
            // Four to a row, or two when the window is narrow.
            .flex_basis(relative(if compact { 0.4 } else { 0.2 }))
            .px_4()
            .py_3()
            .flex()
            .flex_col()
            .gap_1()
            .rounded_lg()
            .bg(theme::surface_raised())
            .border_1()
            .border_color(theme::border())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(widgets::label(label.to_uppercase()))
                    .child(icon(glyph, 16., theme::text_subtle())),
            )
            .child(
                div()
                    .font_family(theme::DISPLAY)
                    .font_weight(theme::SEMIBOLD)
                    .text_size(px(28.))
                    .line_height(px(34.))
                    .child(value.to_string()),
            )
    };

    let messages = app
        .conversations()
        .iter()
        .map(|conversation| conversation.messages as usize)
        .sum();

    div()
        .flex()
        .flex_wrap()
        .gap_4()
        .child(figure("sparkles", app.assistants().len(), t("Assistants")))
        .child(figure("wrench", app.tools().len(), t("Tools")))
        .child(figure(
            "clock",
            app.conversations().len(),
            t("Recent conversations"),
        ))
        .child(figure("chat", messages, t("Recent messages")))
}

/// A bordered block with its heading on a line of its own.
fn panel(title: &'static str, detail: Option<String>) -> Div {
    widgets::card().child(
        div()
            .px_4()
            .py_3()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .border_b_1()
            .border_color(theme::border())
            .child(widgets::title(title))
            .children(detail.map(|detail| {
                div()
                    .text_xs()
                    .text_color(theme::text_subtle())
                    .child(detail)
            })),
    )
}

/// One line of a panel's list: a hairline above every line but the first, and
/// the panel's own corners on the last so its hover stays inside the border.
fn line(id: impl Into<ElementId>, index: usize, last: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px_4()
        .py_3()
        .flex()
        .items_center()
        .gap_3()
        .cursor_pointer()
        .hover(|style| style.bg(theme::surface_sunken()))
        .when(index > 0, |line| {
            line.border_t_1().border_color(theme::border())
        })
        .when(last, |line| line.rounded_b(px(7.)))
}

/// What a list says when it has nothing to show: the filter's fault first.
fn nothing(app: &LynxbyApp, otherwise: &'static str) -> Div {
    let query = app.search().text().trim();

    div()
        .p_4()
        .text_sm()
        .text_color(theme::text_subtle())
        .whitespace_normal()
        .child(if query.is_empty() {
            otherwise.to_string()
        } else {
            tf("Nothing matches “{query}”.", &[("query", query)])
        })
}

fn assistants(app: &LynxbyApp, cx: &mut Context<LynxbyApp>) -> Div {
    let mut panel = panel(
        t("Your assistants"),
        Some(tf(
            "{count} available to you, served and enforced by {host}.",
            &[
                ("count", &app.assistants().len().to_string()),
                ("host", &app.config().host()),
            ],
        )),
    )
    .flex_1()
    .min_w(px(340.));

    let shown = app
        .assistants()
        .iter()
        .filter(|assistant| app.matches(&assistant.name) || app.matches(&assistant.role_label()))
        .collect::<Vec<_>>();

    if shown.is_empty() {
        return panel.child(nothing(
            app,
            if app.working() {
                t("Loading what your account may use…")
            } else {
                t("You have access to no assistants yet. Ask an administrator for access.")
            },
        ));
    }

    let count = shown.len();

    for (index, assistant) in shown.into_iter().enumerate() {
        let id = assistant.id;
        let model = assistant
            .model
            .clone()
            .unwrap_or_else(|| t("routed by Lynxby").to_string());

        panel = panel.child(
            line(("assistant", id as usize), index, index + 1 == count)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    if let Some(assistant) = find(this, id).cloned() {
                        this.open_assistant(assistant, window, cx);
                    }
                }))
                .child(widgets::avatar(&assistant.name, 32.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(theme::SEMIBOLD)
                                .child(assistant.name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme::text_muted())
                                .child(translate(&assistant.role_label())),
                        ),
                )
                .child(widgets::tag(model, theme::text_muted()))
                .child(icon("chevron", 14., theme::text_subtle())),
        );
    }

    panel
}

/// What was already said, so a conversation can be picked up instead of
/// started again. Only conversations whose assistant is still listed appear:
/// an assistant the deployment stopped offering cannot be reopened here.
fn recent(app: &LynxbyApp, cx: &mut Context<LynxbyApp>) -> Div {
    let rows = app
        .conversations()
        .iter()
        .filter_map(|conversation| {
            let assistant = find(app, conversation.assistant_id)?;
            let title = translate(&conversation.title_line());

            (app.matches(&title) || app.matches(&assistant.name))
                .then(|| (conversation.clone(), title, assistant.name.clone()))
        })
        .collect::<Vec<_>>();

    let mut panel = panel(t("Recent conversations"), None)
        .flex_1()
        .min_w(px(300.));

    if rows.is_empty() {
        return panel.child(nothing(
            app,
            if app.working() {
                t("Loading what you talked about…")
            } else {
                t("Nothing yet. Open an assistant to start.")
            },
        ));
    }

    let count = rows.len();

    for (index, (conversation, title, assistant)) in rows.into_iter().enumerate() {
        let messages = match conversation.messages {
            1 => t("1 message").to_string(),
            count => tf("{count} messages", &[("count", &count.to_string())]),
        };
        let session_id = conversation.session_id.clone();

        panel =
            panel.child(
                line(("conversation", index), index, index + 1 == count)
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let found = this
                            .conversations()
                            .iter()
                            .find(|conversation| conversation.session_id == session_id)
                            .cloned();

                        if let Some(conversation) = found {
                            this.open_conversation(conversation, window, cx);
                        }
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .whitespace_normal()
                                    .child(title),
                            )
                            .child(div().text_xs().text_color(theme::text_subtle()).child(
                                format!(
                                    "{assistant}  ·  {}  ·  {messages}",
                                    conversation.last_seen()
                                ),
                            )),
                    )
                    .child(icon("chevron", 14., theme::text_subtle())),
            );
    }

    panel
}

fn tools(app: &LynxbyApp) -> Div {
    let panel = panel(t("Tools this account may call"), None);

    let shown = app
        .tools()
        .iter()
        .filter(|tool| app.matches(&tool.name))
        .map(|tool| widgets::tag(tool.name.clone(), theme::text_muted()).font_family("monospace"))
        .collect::<Vec<_>>();

    if shown.is_empty() {
        return panel.child(nothing(app, t("No tools are exposed to this account.")));
    }

    panel.child(div().p_4().flex().flex_wrap().gap_2().children(shown))
}
