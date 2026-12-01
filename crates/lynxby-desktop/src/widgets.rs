//! Small pieces every screen shares. Style only; behaviour stays with the
//! screen that owns it.

use std::sync::OnceLock;
use std::time::Duration;

use gpui::prelude::FluentBuilder;
use gpui::*;
use lynxby_client::markdown::{self, Block, Inline, Style};

use crate::icons::icon;
use crate::theme;

/// The lynx mark, from the same geometry as `x-public.mark` on the web: head,
/// inner face, ear tufts, two eyes and the nose, in a 100 × 100 box.
pub fn mark(size: f32) -> Div {
    mark_in(size, theme::brand_outline(), theme::brand_inner())
}

/// The mark on a surface that is not the page's, such as the brand colour.
pub fn mark_in(size: f32, outline: Rgba, inner: Rgba) -> Div {
    div().flex_shrink_0().child(
        canvas(
            move |_bounds, _window, _cx| (),
            move |bounds, _state, window, _cx| {
                for (path, colour) in lynx(bounds, outline, inner) {
                    window.paint_path(path, colour);
                }
            },
        )
        .size(px(size)),
    )
}

/// The mark's shapes in paint order, in the colours the web gives them.
fn lynx(bounds: Bounds<Pixels>, outline: Rgba, inner: Rgba) -> Vec<(Path<Pixels>, Rgba)> {
    let scale = f32::from(bounds.size.width) / 100.0;
    let at = move |x: f32, y: f32| {
        point(
            bounds.origin.x + px(x * scale),
            bounds.origin.y + px(y * scale),
        )
    };

    let head = [
        (59., 36.),
        (76., 17.),
        (82., 46.),
        (88., 63.),
        (76., 87.),
        (61., 79.),
        (39., 79.),
        (24., 87.),
        (12., 63.),
        (18., 46.),
        (24., 17.),
        (41., 36.),
    ];

    let face = [
        (61.9, 42.5),
        (72.2, 30.9),
        (75.7, 47.7),
        (81., 62.6),
        (73.2, 78.1),
        (62.6, 72.5),
        (37.4, 72.5),
        (26.8, 78.1),
        (19., 62.6),
        (24.3, 47.7),
        (27.8, 30.9),
        (38.1, 42.5),
    ];

    let mut layers = Vec::new();
    let mut add = |path: Option<Path<Pixels>>, colour: Rgba| {
        if let Some(path) = path {
            layers.push((path, colour));
        }
    };

    add(polygon(&at, &head), outline);
    add(polygon(&at, &face), inner);

    for tuft in [
        [(22.9, 22.2), (26.8, 3.), (29.6, 23.3)],
        [(77.1, 22.2), (73.2, 3.), (70.4, 23.3)],
    ] {
        add(polygon(&at, &tuft), outline);
    }

    for eye in [(37.5, 54.), (62.5, 54.)] {
        add(disc(&at, eye.0, eye.1, 3.4), outline);
    }

    add(
        polygon(&at, &[(46.2, 66.), (53.8, 66.), (50., 71.)]),
        outline,
    );

    layers
}

fn polygon(at: &impl Fn(f32, f32) -> Point<Pixels>, points: &[(f32, f32)]) -> Option<Path<Pixels>> {
    let mut builder = PathBuilder::fill();

    for (index, (x, y)) in points.iter().enumerate() {
        if index == 0 {
            builder.move_to(at(*x, *y));
        } else {
            builder.line_to(at(*x, *y));
        }
    }

    builder.close();
    builder.build().ok()
}

/// A filled circle, as a polygon: the eyes are 3.4 units across in a 100 unit
/// box, so twenty segments are already rounder than the pixels.
fn disc(
    at: &impl Fn(f32, f32) -> Point<Pixels>,
    cx: f32,
    cy: f32,
    radius: f32,
) -> Option<Path<Pixels>> {
    let points = (0..20)
        .map(|step| {
            let angle = step as f32 / 20.0 * std::f32::consts::TAU;

            (cx + radius * angle.cos(), cy + radius * angle.sin())
        })
        .collect::<Vec<_>>();

    polygon(at, &points)
}

/// The name in the display face. The caller sets its size.
pub fn wordmark() -> Div {
    div()
        .font_family(theme::DISPLAY)
        .font_weight(theme::SEMIBOLD)
        .child("Lynxby")
}

/// The shape the primary button and its disabled twin share.
fn button(label: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .px_4()
        .py_2()
        .rounded_md()
        .text_sm()
        .font_weight(theme::SEMIBOLD)
        .child(label)
}

/// A primary action. The caller adds `.on_click()`.
pub fn primary_button(id: impl Into<ElementId>, label: impl IntoElement) -> Stateful<Div> {
    button(label)
        .id(id)
        .bg(theme::primary())
        .text_color(theme::primary_foreground())
        .cursor_pointer()
        .hover(|style| style.bg(theme::primary_hover()))
}

/// A primary action that cannot be taken right now. Its own element and not
/// the primary button recoloured, whose hover would paint the brand colour
/// under the muted label.
pub fn disabled_button(label: impl IntoElement) -> Div {
    button(label)
        .bg(theme::surface_sunken())
        .text_color(theme::text_subtle())
}

/// A secondary action.
pub fn ghost_button(id: impl Into<ElementId>, label: impl IntoElement) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(theme::border_strong())
        .bg(theme::surface_raised())
        .text_color(theme::text_muted())
        .text_xs()
        .cursor_pointer()
        .hover(|style| style.bg(theme::surface_sunken()).text_color(theme::text()))
        .child(label)
}

/// A button that is only an icon. The caller adds `.on_click()`.
pub fn icon_button(id: impl Into<ElementId>, name: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_shrink_0()
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(theme::surface_sunken()))
        .child(icon(name, 18., theme::text_muted()))
}

/// An on/off switch, drawn only: the row around it takes the click.
pub fn switch(on: bool) -> Div {
    div()
        .flex_shrink_0()
        .w(px(36.))
        .h(px(20.))
        .p(px(2.))
        .rounded_full()
        .flex()
        .when(on, |track| track.justify_end())
        .bg(if on {
            theme::primary()
        } else {
            theme::border_strong()
        })
        .child(
            div()
                .size(px(16.))
                .rounded_full()
                .bg(theme::primary_foreground()),
        )
}

/// What was typed and the cursor, in the order they are read: the cursor
/// comes before the placeholder while the field is empty, and after the text
/// once there is any.
pub fn typed(focused: bool, text: &str, placeholder: &str) -> Div {
    typed_in(
        focused,
        text,
        placeholder,
        theme::text(),
        theme::text_subtle(),
    )
}

/// A field on a surface that is not the page's: `ink` for what was typed and
/// the cursor, `faint` for the placeholder.
pub fn typed_in(focused: bool, text: &str, placeholder: &str, ink: Rgba, faint: Rgba) -> Div {
    let empty = text.trim().is_empty();
    let body = div()
        .min_h(px(22.))
        .text_sm()
        .line_height(px(22.))
        .text_color(if empty { faint } else { ink })
        .child(if empty {
            placeholder.to_string()
        } else {
            text.to_string()
        });

    let caret = div().w(px(6.)).flex().justify_end().child(
        div()
            .w(px(2.))
            .h(px(18.))
            .rounded(px(1.))
            .when(focused, |caret| caret.bg(ink)),
    );

    let row = div().flex_1().min_w_0().flex().items_center();

    if empty {
        row.child(caret).child(body)
    } else {
        row.child(body).child(caret)
    }
}

/// The assistant's initial on a tile, so its rows and replies are easy to spot.
pub fn avatar(name: &str, size: f32) -> Div {
    let initial = name
        .chars()
        .find(|character| character.is_alphanumeric())
        .map(|character| character.to_uppercase().to_string())
        .unwrap_or_default();

    div()
        .flex_shrink_0()
        .size(px(size))
        .rounded(px(size * 0.2))
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::surface_sunken())
        .border_1()
        .border_color(theme::border())
        .text_color(theme::link())
        .text_size(px(size * 0.45))
        .font_weight(theme::SEMIBOLD)
        .child(initial)
}

pub fn tag(label: impl Into<SharedString>, tint: Rgba) -> Div {
    div()
        .px_2()
        .py_0p5()
        .rounded(px(4.))
        .bg(theme::surface_sunken())
        .text_color(tint)
        .text_xs()
        .child(label.into())
}

pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .rounded_lg()
        .bg(theme::surface_raised())
        .border_1()
        .border_color(theme::border())
}

/// A card's heading, in the display face.
pub fn title(text: impl Into<SharedString>) -> Div {
    div()
        .font_family(theme::DISPLAY)
        .font_weight(theme::SEMIBOLD)
        .text_base()
        .child(text.into())
}

pub fn label(text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(theme::SEMIBOLD)
        .text_color(theme::text_subtle())
        .child(text.into())
}

pub fn error_box(message: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .p_3()
        .rounded_md()
        .bg(theme::danger_surface())
        .text_color(theme::danger())
        .text_sm()
        .child(message.into())
}

pub fn info_box(message: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .p_3()
        .rounded_md()
        .bg(theme::surface_sunken())
        .text_color(theme::text_subtle())
        .text_sm()
        .child(message.into())
}

/// Whether the desktop asked for less motion. GNOME's switch is read once;
/// `LYNXBY_REDUCED_MOTION=1` forces it anywhere.
///
/// shortcut: macOS and Windows accessibility settings are not read yet; add
/// them when GPUI exposes them.
pub fn reduced_motion() -> bool {
    static REDUCED: OnceLock<bool> = OnceLock::new();

    *REDUCED.get_or_init(|| {
        if std::env::var("LYNXBY_REDUCED_MOTION").is_ok_and(|value| value == "1") {
            return true;
        }

        std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "enable-animations"])
            .output()
            .is_ok_and(|output| String::from_utf8_lossy(&output.stdout).trim() == "false")
    })
}

/// Three dots that rise in turn while the assistant is answering, the same
/// rhythm as the embed widget. Still dots when motion is reduced.
pub fn typing(id: impl Into<SharedString>) -> AnyElement {
    let id = id.into();
    let mut row = div().flex().items_center().gap(px(5.)).h(px(18.));

    for index in 0..3 {
        let dot = div()
            .size(px(7.))
            .rounded_full()
            .bg(theme::text_muted())
            .relative();

        if reduced_motion() {
            row = row.child(dot.opacity(0.55));
            continue;
        }

        let offset = index as f32 * 0.125;
        row = row.child(dot.with_animation(
            SharedString::from(format!("{id}-{index}")),
            Animation::new(Duration::from_millis(1200)).repeat(),
            move |dot, delta| {
                let phase = (delta - offset).rem_euclid(1.0);
                // Up in the first quarter of the cycle, down in the second.
                let lift = if phase < 0.25 {
                    phase / 0.25
                } else if phase < 0.5 {
                    1.0 - (phase - 0.25) / 0.25
                } else {
                    0.0
                };

                dot.opacity(0.4 + 0.6 * lift).top(px(-3. * lift))
            },
        ));
    }

    row.into_any_element()
}

/// A new message settles into place once, the way the embed's bubbles do.
pub fn fade_in(id: impl Into<ElementId>, element: Div) -> AnyElement {
    if reduced_motion() {
        return element.into_any_element();
    }

    element
        .relative()
        .with_animation(
            id,
            Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
            |element, delta| element.opacity(delta).top(px(6. * (1. - delta))),
        )
        .into_any_element()
}

/// An answer's Markdown as blocks the eye can scan.
pub fn markdown_view(source: &str) -> Div {
    let mut column = div().flex().flex_col().gap_3().text_sm();

    for block in markdown::parse(source) {
        column = column.child(match block {
            Block::Heading(level, text) => div()
                .pt_1()
                .font_weight(theme::SEMIBOLD)
                .when(level <= 2, |heading| heading.text_base())
                .child(styled(text)),
            Block::Paragraph(text) => div().line_height(px(22.)).child(styled(text)),
            Block::Quote(text) => div()
                .pl_3()
                .border_l_2()
                .border_color(theme::border_strong())
                .text_color(theme::text_muted())
                .line_height(px(22.))
                .child(styled(text)),
            Block::List(items) => {
                let mut list = div().flex().flex_col().gap_1();

                for (marker, text) in items {
                    list = list.child(
                        div()
                            .flex()
                            .gap_2()
                            .line_height(px(22.))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .min_w(px(14.))
                                    .text_color(theme::text_subtle())
                                    .child(marker),
                            )
                            .child(div().flex_1().child(styled(text))),
                    );
                }

                list
            }
            Block::Code(code) => div()
                .p_3()
                .rounded_md()
                .bg(theme::surface_sunken())
                .font_family("monospace")
                .text_xs()
                .line_height(px(18.))
                .text_color(theme::text_muted())
                .child(code),
            Block::Rule => div().h(px(1.)).bg(theme::border()),
        });
    }

    column
}

fn styled(text: Inline) -> StyledText {
    let highlights = text
        .spans
        .into_iter()
        .map(|(range, style)| {
            let highlight = match style {
                Style::Bold => HighlightStyle {
                    font_weight: Some(theme::SEMIBOLD),
                    ..HighlightStyle::default()
                },
                Style::Italic => HighlightStyle {
                    font_style: Some(FontStyle::Italic),
                    ..HighlightStyle::default()
                },
                Style::Code => HighlightStyle {
                    background_color: Some(theme::surface_sunken().into()),
                    color: Some(theme::accent_foreground().into()),
                    ..HighlightStyle::default()
                },
                Style::Link => HighlightStyle {
                    color: Some(theme::link().into()),
                    underline: Some(UnderlineStyle {
                        thickness: px(1.),
                        color: Some(theme::link().into()),
                        wavy: false,
                    }),
                    ..HighlightStyle::default()
                },
            };

            (range, highlight)
        })
        .collect::<Vec<_>>();

    StyledText::new(text.text).with_highlights(highlights)
}

#[cfg(test)]
mod tests {
    use super::lynx;
    use crate::theme;
    use gpui::{point, px, size, Bounds, Pixels};

    fn boxed(edge: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(edge), px(edge)),
        }
    }

    #[test]
    fn the_mark_is_the_whole_animal_in_both_colours() {
        let layers = lynx(boxed(100.), theme::brand_outline(), theme::brand_inner());

        // Head, face, two tufts, two eyes, nose.
        assert_eq!(layers.len(), 7);
        assert_eq!(layers[1].1, theme::brand_inner());
        assert_eq!(layers[0].1, theme::brand_outline());
    }

    #[test]
    fn every_size_draws_every_shape() {
        for edge in [16., 28., 44., 280.] {
            assert_eq!(
                lynx(boxed(edge), theme::brand_outline(), theme::brand_inner()).len(),
                7,
                "at {edge}px"
            );
        }
    }
}
