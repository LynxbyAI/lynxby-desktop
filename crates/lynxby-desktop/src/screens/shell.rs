//! The frame every signed-in screen sits in, laid out as the web console is:
//! the brand's bar across the top, the menu down the side, and one page
//! beside it under a line that says where you are.

use gpui::prelude::FluentBuilder;
use gpui::*;

use crate::app::LynxbyApp;
use crate::i18n::{t, translate};
use crate::icons::icon;
use crate::screens::{assistants, chat};
use crate::theme;
use crate::widgets;

const MENU: f32 = 256.;
const MENU_FOLDED: f32 = 48.;
/// What leads a row: an icon or an assistant's tile.
const LEAD: f32 = 20.;
/// What is left for a row's name in the open menu: the menu less its border,
/// the row's accent line, its padding, what leads it and the gap after that.
const NAME: f32 = MENU - 1. - 2. - 14. - LEAD - 8. - 12.;
/// Below this the home page stacks its figures two to a row.
const HOME_WIDE: f32 = 800.;

pub fn render(app: &mut LynxbyApp, window: &mut Window, cx: &mut Context<LynxbyApp>) -> Div {
    let width = f32::from(window.viewport_size().width);
    let folded = app.menu_folded();
    let compact = width - if folded { MENU_FOLDED } else { MENU } < HOME_WIDE;

    let page = if app.chat().is_some() {
        chat::render(app, window, cx)
    } else {
        assistants::render(app, compact, cx)
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .child(bar(app, window, cx))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .child(menu(app, folded, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(trail(app, cx))
                        .child(div().flex_1().min_h_0().flex().child(page)),
                ),
        )
}

/// Text cut to `width` with an ellipsis. GPUI 0.2 leaves the ellipsis out
/// unless it knows the width before it first measures the text, which a flex
/// row does not tell it, so the shell measures its names itself.
fn fitted(
    text: impl Into<SharedString>,
    width: f32,
    size: f32,
    weight: FontWeight,
    cx: &App,
) -> SharedString {
    let face = Font {
        weight,
        ..font("Manrope")
    };

    cx.text_system().line_wrapper(face, px(size)).truncate_line(
        text.into(),
        px(width),
        "…",
        &mut Vec::new(),
    )
}

/// An icon button on the brand colour.
fn bar_button(id: impl Into<ElementId>, name: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_shrink_0()
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(rgba(0xffffff1f)))
        .child(icon(name, 18., theme::primary_foreground()))
}

/// The brand's bar: whose console this is, the filter, and who is signed in.
fn bar(app: &LynxbyApp, window: &mut Window, cx: &mut Context<LynxbyApp>) -> Div {
    let ink = theme::primary_foreground();
    let focused = app.search_input().is_focused(window);

    let user = app
        .me()
        .map(|me| me.display_name())
        .unwrap_or_else(|| t("Signed in").to_string());
    let email = app.me().and_then(|me| me.email.clone()).unwrap_or_default();
    let organisation = app
        .me()
        .map(|me| me.organisation_name())
        .unwrap_or_default();
    let initials = user
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect::<String>();

    div()
        .flex_shrink_0()
        .h(px(48.))
        .px_2()
        .flex()
        .items_center()
        .gap_3()
        .bg(theme::primary())
        .text_color(ink)
        .child(
            bar_button("menu-fold", "menu")
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| this.toggle_menu(cx))),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap_2()
                .child(widgets::mark_in(24., ink, theme::primary()))
                .child(widgets::wordmark().text_base()),
        )
        .when(!organisation.is_empty(), |bar| {
            bar.child(
                div()
                    .flex_shrink_0()
                    .w(px(1.))
                    .h(px(20.))
                    .bg(rgba(0xffffff40)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_sm()
                    .whitespace_nowrap()
                    .child(fitted(organisation, 180., 14., FontWeight::NORMAL, cx)),
            )
        })
        .child(
            div().flex_1().min_w_0().flex().justify_center().child(
                div()
                    .id("search")
                    .track_focus(app.search_input())
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                        this.on_search_key(event, cx)
                    }))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, _cx| {
                        window.focus(this.search_input());
                    }))
                    .flex_1()
                    .max_w(px(576.))
                    .h(px(32.))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded_md()
                    .bg(rgba(0xffffff26))
                    .border_1()
                    .border_color(if focused { ink } else { rgba(0xffffff40) })
                    .cursor_text()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(icon("search", 16., ink))
                    .child(widgets::typed_in(
                        focused,
                        app.search().text(),
                        t("Search assistants and conversations…"),
                        ink,
                        rgba(0xffffffc7),
                    )),
            ),
        )
        .child(
            bar_button("refresh", "refresh")
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| this.load(cx))),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .items_end()
                .whitespace_nowrap()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .child(fitted(user, 180., 12., FontWeight::MEDIUM, cx)),
                )
                .when(!email.is_empty(), |who| {
                    who.child(div().text_size(px(11.)).child(fitted(
                        email,
                        180.,
                        11.,
                        FontWeight::NORMAL,
                        cx,
                    )))
                }),
        )
        .child(
            div()
                .flex_shrink_0()
                .size(px(28.))
                .mr_1()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(ink)
                .text_color(theme::primary())
                .text_size(px(11.))
                .font_weight(theme::SEMIBOLD)
                .child(initials),
        )
}

/// Where this page is, under the bar: home, or the assistant that is open.
fn trail(app: &LynxbyApp, cx: &mut Context<LynxbyApp>) -> Div {
    let step = || icon("chevron", 12., theme::text_subtle());
    let here = |name: String| {
        div()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme::text())
            .child(name)
    };

    let trail = div()
        .flex_shrink_0()
        .h(px(36.))
        .px_5()
        .flex()
        .items_center()
        .gap_2()
        .bg(theme::surface_raised())
        .border_b_1()
        .border_color(theme::border())
        .text_sm()
        .text_color(theme::text_subtle())
        .child(
            div()
                .id("trail-home")
                .cursor_pointer()
                .child(icon("home", 16., theme::text_subtle()))
                .on_click(
                    cx.listener(|this, _: &ClickEvent, _window, cx| this.back_to_assistants(cx)),
                ),
        )
        .child(step());

    match app.chat() {
        Some(chat) => trail
            .child(t("Assistants"))
            .child(step())
            .child(here(chat.assistant.name.clone())),
        None => trail.child(here(t("Home").to_string())),
    }
}

/// One line of the menu: what leads it, then its name unless the menu is folded.
fn row(
    id: impl Into<ElementId>,
    folded: bool,
    active: bool,
    lead: impl IntoElement,
    name: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    row_with(id, folded, active, lead, name, NAME, cx)
}

/// A row whose name shares the line with something after it, so has less room.
fn row_with(
    id: impl Into<ElementId>,
    folded: bool,
    active: bool,
    lead: impl IntoElement,
    name: impl Into<SharedString>,
    room: f32,
    cx: &App,
) -> Stateful<Div> {
    let weight = if active {
        theme::SEMIBOLD
    } else {
        FontWeight::NORMAL
    };

    div()
        .id(id)
        .flex_shrink_0()
        .h(px(32.))
        .flex()
        .items_center()
        .gap_2()
        .border_l_2()
        .text_sm()
        .cursor_pointer()
        .map(|row| {
            if folded {
                row.justify_center()
            } else {
                row.pl(px(14.)).pr_3()
            }
        })
        .map(|row| {
            if active {
                row.border_color(theme::primary())
                    .bg(theme::surface_sunken())
                    .text_color(theme::text())
                    .font_weight(theme::SEMIBOLD)
            } else {
                row.border_color(transparent_black())
                    .text_color(theme::text_muted())
                    .hover(|style| style.bg(theme::surface_sunken()))
            }
        })
        .child(
            div()
                .flex_shrink_0()
                .w(px(LEAD))
                .flex()
                .justify_center()
                .child(lead),
        )
        .when(!folded, |row| {
            row.child(
                div()
                    .flex_shrink_0()
                    .w(px(room))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(fitted(name, room, 14., weight, cx)),
            )
        })
}

/// A heading over a group of rows and how many there are; a hairline once the
/// menu is folded.
fn group(folded: bool, name: &str, count: usize) -> Div {
    if folded {
        return div().flex_shrink_0().my_2().h(px(1.)).bg(theme::border());
    }

    div()
        .flex_shrink_0()
        .h(px(32.))
        .mt_2()
        .px_4()
        .flex()
        .items_center()
        .justify_between()
        .text_xs()
        .child(
            div()
                .font_weight(theme::SEMIBOLD)
                .child(name.to_uppercase()),
        )
        .child(
            div()
                .text_color(theme::text_subtle())
                .child(count.to_string()),
        )
}

fn menu(app: &LynxbyApp, folded: bool, cx: &mut Context<LynxbyApp>) -> Div {
    let open_assistant = app.chat().map(|chat| chat.assistant.id);
    let open_session = app.chat().map(|chat| chat.session_id.clone());
    let home = open_assistant.is_none();

    let assistants = app
        .assistants()
        .iter()
        .filter(|assistant| app.matches(&assistant.name) || app.matches(&assistant.role_label()))
        .collect::<Vec<_>>();

    // Only conversations whose assistant is still listed can be reopened.
    let conversations = app
        .conversations()
        .iter()
        .filter_map(|conversation| {
            let assistant = app
                .assistants()
                .iter()
                .find(|assistant| assistant.id == conversation.assistant_id)?;
            let title = translate(&conversation.title_line());

            (app.matches(&title) || app.matches(&assistant.name))
                .then(|| (title, conversation.session_id.clone()))
        })
        .collect::<Vec<_>>();

    let mut rows = div()
        .id("menu-rows")
        .flex_1()
        .min_h_0()
        .py_2()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .child(
            row(
                "menu-home",
                folded,
                home,
                icon(
                    "home",
                    16.,
                    if home {
                        theme::text()
                    } else {
                        theme::text_subtle()
                    },
                ),
                t("Home"),
                cx,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| this.back_to_assistants(cx))),
        )
        .child(group(folded, t("Assistants"), assistants.len()));

    for assistant in assistants {
        let id = assistant.id;

        rows = rows.child(
            row(
                ("menu-assistant", id as usize),
                folded,
                open_assistant == Some(id),
                widgets::avatar(&assistant.name, LEAD),
                assistant.name.clone(),
                cx,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if let Some(assistant) = this
                    .assistants()
                    .iter()
                    .find(|assistant| assistant.id == id)
                    .cloned()
                {
                    this.open_assistant(assistant, window, cx);
                }
            })),
        );
    }

    // Conversations are told apart by their title, which a folded menu cannot show.
    if !folded {
        rows = rows.child(group(folded, t("Recent"), conversations.len()));

        for (index, (title, session_id)) in conversations.into_iter().enumerate() {
            let open = open_session.as_deref() == Some(session_id.as_str());

            rows = rows.child(
                row(
                    ("menu-conversation", index),
                    folded,
                    false,
                    icon("clock", 16., theme::text_subtle()),
                    title,
                    cx,
                )
                .when(open, |row| row.text_color(theme::text()))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    let found = this
                        .conversations()
                        .iter()
                        .find(|conversation| conversation.session_id == session_id)
                        .cloned();

                    if let Some(conversation) = found {
                        this.open_conversation(conversation, window, cx);
                    }
                })),
            );
        }
    }

    let theme_lead = icon(
        if theme::is_dark() { "sun" } else { "moon" },
        16.,
        theme::text_subtle(),
    );

    div()
        .flex_shrink_0()
        .w(px(if folded { MENU_FOLDED } else { MENU }))
        .flex()
        .flex_col()
        .bg(theme::surface_raised())
        .border_r_1()
        .border_color(theme::border())
        .child(rows)
        .child(
            div()
                .flex_shrink_0()
                .py_2()
                .flex()
                .flex_col()
                .border_t_1()
                .border_color(theme::border())
                .child(
                    row_with(
                        "menu-theme",
                        folded,
                        false,
                        theme_lead,
                        t("Dark mode"),
                        NAME - 36. - 8.,
                        cx,
                    )
                    .when(!folded, |row| row.child(widgets::switch(theme::is_dark())))
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.toggle_theme(cx)),
                    ),
                )
                .child(
                    row(
                        "sign-out",
                        folded,
                        false,
                        icon("logout", 16., theme::danger()),
                        t("Sign out"),
                        cx,
                    )
                    .text_color(theme::danger())
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, _cx| this.sign_out(None)),
                    ),
                ),
        )
}
