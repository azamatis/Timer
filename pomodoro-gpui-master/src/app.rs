use crate::infrastructure::assets::{Assets, resolve_assets_dir};
use crate::services::audio::AudioEngine;
use crate::ui::screens::focus_screen::FocusScreen;
use gpui::{App, AppContext, Application, Bounds, WindowBounds, WindowOptions, px, size};
use tracing::error;
//test v3 test  new commit to the test branch new commit
// define width, height
const WINDOW_WIDTH: f32 = 390.0;
const WINDOW_HEIGHT: f32 = 800.0;

// this is where the app is assembled
pub fn run() {
    let assets_dir = resolve_assets_dir();

    Application::new()
        .with_assets(Assets::new(assets_dir.clone()))
        .run(move |cx: &mut App| {
            let audio = AudioEngine::new(assets_dir.join("sounds"));

            let bounds = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);

            let opened = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |_window, cx| cx.new(|_cx| FocusScreen::new(audio)),
            );

            if let Err(err) = opened {
                error!("could not open the main window: {err}");
                cx.quit();
                return;
            }

            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.activate(true);
        })
}
