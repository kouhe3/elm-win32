//! Demonstrates `Cmd::perform`: `init` starts a background task, and the
//! message it returns reaches `update` through the normal TEA loop.

use elm_win32::{Cmd, Column, Label, Program, Widget, WindowConfig};
use std::time::Duration;

#[derive(Clone)]
enum Msg {
    Loaded(String),
}

struct App;

impl Program for App {
    type Model = String;
    type Msg = Msg;

    fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
        (
            "loading...".to_string(),
            Cmd::perform(|| {
                std::thread::sleep(Duration::from_millis(400));
                Msg::Loaded(format!(
                    "loaded on worker thread {:?}",
                    std::thread::current().id()
                ))
            }),
        )
    }

    fn update(&self, msg: Self::Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
        match msg {
            Msg::Loaded(text) => {
                println!("perform delivered: {text}");
                *model = text;
            }
        }
        Cmd::none()
    }

    fn view(&self, model: &Self::Model) -> Widget<Self::Msg> {
        Column::new()
            .padding_all(16.0)
            .spacing(8.0)
            .push(Label::new("Cmd::perform demo"))
            .push(Label::new(model))
            .into()
    }
}

fn main() {
    let code = App.run(WindowConfig::new("Cmd::perform", 360.0, 160.0));
    std::process::exit(code);
}
