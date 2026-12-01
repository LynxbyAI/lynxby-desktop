//! One stroke set for the window, drawn like the web's `Icon.vue`: a screen
//! names an icon and this file owns the path data, on a 24 unit grid.

use std::borrow::Cow;

use gpui::{px, svg, AssetSource, Result, Rgba, SharedString, Styled, Svg};

fn paths(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "chat" => &["M4 5.5A1.5 1.5 0 0 1 5.5 4h13A1.5 1.5 0 0 1 20 5.5v9a1.5 1.5 0 0 1-1.5 1.5H10l-4 3.5V16h-.5A1.5 1.5 0 0 1 4 14.5z"],
        "chevron" => &["m9 6 6 6-6 6"],
        "clock" => &["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z", "M12 7.5V12l3 2"],
        "close" => &["M6 6l12 12", "M18 6 6 18"],
        "home" => &["M3 10.5 12 3l9 7.5", "M5 9.5V21h14V9.5", "M9.5 21v-6h5v6"],
        "logout" => &[
            "M9 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h3",
            "m15 16 4-4-4-4",
            "M19 12H9",
        ],
        "menu" => &["M4 7h16", "M4 12h16", "M4 17h16"],
        "moon" => &["M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z"],
        "plus" => &["M12 5v14", "M5 12h14"],
        "refresh" => &[
            "M20 11a8 8 0 0 0-14.3-4.3L4 8.5",
            "M4 4v4.5h4.5",
            "M4 13a8 8 0 0 0 14.3 4.3l1.7-1.8",
            "M20 20v-4.5h-4.5",
        ],
        "search" => &["M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16z", "m21 21-4.3-4.3"],
        "send" => &["M12 19V5", "m6 11 6-6 6 6"],
        "sparkles" => &[
            "M12 3.5l1.6 4.7 4.7 1.6-4.7 1.6L12 16l-1.6-4.6-4.7-1.6 4.7-1.6z",
            "M18.5 15.5l.7 2 2 .7-2 .7-.7 2-.7-2-2-.7 2-.7z",
        ],
        "sun" => &[
            "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
            "M12 3v2M12 19v2M3 12h2M19 12h2",
            "m5.6 5.6 1.4 1.4M17 17l1.4 1.4M5.6 18.4 7 17M17 7l1.4-1.4",
        ],
        "wrench" => {
            &["M14.5 6.5a4 4 0 0 0-5 5L4 17l3 3 5.5-5.5a4 4 0 0 0 5-5l-2.5 2.5-3-3z"]
        }
        _ => return None,
    })
}

fn document(name: &str) -> Option<String> {
    let body = paths(name)?
        .iter()
        .map(|path| format!(r#"<path d="{path}"/>"#))
        .collect::<String>();

    Some(format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"##
    ))
}

/// Serves each icon to GPUI as an SVG document under its bare name.
pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(document(path).map(|svg| Cow::Owned(svg.into_bytes())))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

/// GPUI paints an SVG in its own text colour and does not inherit one, so
/// the colour is part of the call.
pub fn icon(name: &'static str, size: f32, colour: Rgba) -> Svg {
    debug_assert!(paths(name).is_some(), "no drawing for the icon {name}");

    svg()
        .path(name)
        .size(px(size))
        .flex_shrink_0()
        .text_color(colour)
}

#[cfg(test)]
mod tests {
    use super::document;

    #[test]
    fn an_icon_is_one_path_per_stroke_and_an_unknown_name_is_nothing() {
        let home = document("home").expect("the home icon");

        assert_eq!(home.matches("<path").count(), 3);
        assert!(home.starts_with("<svg") && home.ends_with("</svg>"));
        assert_eq!(document("no-such-icon"), None);
    }
}
