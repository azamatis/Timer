mod icon_button;
mod sound_button;
pub mod stepper;

pub use icon_button::IconButton;
pub use sound_button::SoundButton;

use gpui::{App, ClickEvent, Div, Stateful, Window, prelude::*};

pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

fn with_click(element: Stateful<Div>, handler: Option<ClickHandler>) -> Stateful<Div> {
    match handler {
        Some(handler) => element.on_click(move |event, window, cx| handler(event, window, cx)),
        None => element,
    }
}
