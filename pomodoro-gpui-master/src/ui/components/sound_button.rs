use crate::domain::pomodoro::Phase;
use crate::domain::sound::Sound;
use crate::ui::components::{ClickHandler, with_click};
use crate::ui::theme;
use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window,
    div, px, rgb, svg,
};

fn label(sound: Sound) -> &'static str {
    match sound {
        Sound::Rain => "Rain",
        Sound::Wind => "Wind",
        Sound::Wave => "Wave",
        Sound::Fire => "Fire",
    }
}

fn icon(sound: Sound) -> &'static str {
    match sound {
        Sound::Rain => "icons/rain.svg",
        Sound::Wind => "icons/wind.svg",
        Sound::Wave => "icons/wave.svg",
        Sound::Fire => "icons/fire.svg",
    }
}

#[derive(IntoElement)]
pub struct SoundButton {
    sound: Sound,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl SoundButton {
    pub fn new(sound: Sound, selected: bool) -> Self {
        Self {
            sound,
            selected,
            on_click: None,
        }
    }
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for SoundButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let selected = self.selected;
        let accent = theme::phase_accent(Phase::Focus);

        let button = div()
            .id(label(self.sound))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .w(px(72.))
            .h(px(76.))
            .rounded_xl()
            .border_1()
            .border_color(rgb(if selected { accent } else { theme::LINE }))
            .bg(rgb(if selected {
                theme::ACCENT_SOFT
            } else {
                theme::SURFACE
            }))
            .cursor_pointer()
            .child(
                svg()
                    .path(icon(self.sound))
                    .w(px(22.))
                    .h(px(22.))
                    .text_color(rgb(if selected { accent } else { theme::INK })),
            )
            .child(div().text_xs().child(label(self.sound)));

        with_click(button, self.on_click)
    }
}
