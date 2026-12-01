mod app;
mod i18n;
mod icons;
mod screens;
mod theme;
mod widgets;

use gpui::*;
use lynxby_client::store::Store;
use lynxby_client::Config;

fn main() {
    let config = match Config::from_process() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };

    let store = Store::default_store();
    i18n::set_from_system();

    Application::new()
        .with_assets(icons::Icons)
        .run(move |cx: &mut App| {
            // The product fonts ship with the app (SIL OFL, see assets/fonts), so
            // weights render on machines that have neither Manrope nor Outfit.
            cx.text_system()
                .add_fonts(vec![
                    include_bytes!("../assets/fonts/Manrope-Regular.ttf")
                        .as_slice()
                        .into(),
                    include_bytes!("../assets/fonts/Manrope-SemiBold.ttf")
                        .as_slice()
                        .into(),
                    include_bytes!("../assets/fonts/Outfit-SemiBold.ttf")
                        .as_slice()
                        .into(),
                ])
                .expect("load the bundled fonts");

            let bounds = Bounds::centered(None, size(px(1320.), px(860.)), cx);

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(880.), px(600.))),
                app_id: Some("com.lynxby.desktop".to_string()),
                titlebar: Some(TitlebarOptions {
                    title: Some("Lynxby".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            cx.open_window(options, move |window, cx| {
                // The window starts in the system's theme, or the one `LYNXBY_THEME`
                // names; the menu's switch changes it.
                theme::set_dark(match std::env::var("LYNXBY_THEME").as_deref() {
                    Ok("dark") => true,
                    Ok("light") => false,
                    _ => matches!(
                        window.appearance(),
                        WindowAppearance::Dark | WindowAppearance::VibrantDark
                    ),
                });

                let config = config.clone();
                let store = store.clone();

                cx.new(move |cx| app::LynxbyApp::new(config, store, cx))
            })
            .expect("open the Lynxby window");

            cx.activate(true);
        });
}
