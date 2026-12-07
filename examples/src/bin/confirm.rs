use elm_win32::{Cmd, Program, TextEdit, Widget, WindowConfig};

#[derive(Clone)]
enum Msg {
    Edited(String),
    CloseRequested,
    Confirmed(bool),
}

struct App;

impl Program for App {
    type Model = String;
    type Msg = Msg;

    fn init(&self) -> (String, Cmd<Msg>) {
        (String::new(), Cmd::none())
    }

    fn close_msg(&self) -> Option<Msg> {
        Some(Msg::CloseRequested)
    }

    fn update(&self, msg: Msg, text: &mut String) -> Cmd<Msg> {
        match msg {
            Msg::Edited(value) => *text = value,
            Msg::CloseRequested if !text.is_empty() => {
                return Cmd::confirm(
                    "Discard edits?",
                    "Discard the unsaved text?",
                    Msg::Confirmed,
                );
            }
            Msg::CloseRequested | Msg::Confirmed(true) => return Cmd::quit(0),
            Msg::Confirmed(false) => {}
        }
        Cmd::none()
    }

    fn view(&self, text: &String) -> Widget<Msg> {
        TextEdit::new(text).on_change(Msg::Edited).into()
    }
}

fn main() {
    std::process::exit(App.run(WindowConfig::new("Close confirmation", 360.0, 160.0)));
}
