use elm_win32::{
    Button, Cmd, Column, EditStyle, KeyCombination, Label, Program, TextEdit, Widget, WindowConfig,
};
use std::path::PathBuf;

#[derive(Clone)]
enum Msg {
    Open,
    Picked(Result<Option<PathBuf>, u32>),
    Loaded(u64, Result<String, String>),
}

#[derive(Default)]
struct Model {
    text: String,
    status: String,
    request: u64,
}

struct App;

impl Program for App {
    type Model = Model;
    type Msg = Msg;

    fn init(&self) -> (Model, Cmd<Msg>) {
        (Model::default(), Cmd::none())
    }

    fn shortcuts(&self) -> Vec<(KeyCombination, Msg)> {
        vec![(KeyCombination::new(b'O', 2), Msg::Open)]
    }

    fn update(&self, msg: Msg, model: &mut Model) -> Cmd<Msg> {
        match msg {
            Msg::Open => {
                return Cmd::open_file(
                    "Open text file",
                    &[("Text files", "*.txt;*.log"), ("All files", "*.*")],
                    Msg::Picked,
                );
            }
            Msg::Picked(Ok(Some(path))) => {
                model.request += 1;
                let request = model.request;
                model.status = format!("Reading {}…", path.display());
                return Cmd::perform(move || {
                    Msg::Loaded(
                        request,
                        std::fs::read_to_string(&path)
                            .map_err(|err| format!("{}: {err}", path.display())),
                    )
                });
            }
            Msg::Picked(Err(code)) => model.status = format!("File picker failed (0x{code:04X})"),
            Msg::Loaded(request, result) if request == model.request => match result {
                Ok(text) => {
                    model.text = text;
                    model.status.clear();
                }
                Err(error) => model.status = error,
            },
            Msg::Picked(Ok(None)) | Msg::Loaded(..) => {}
        }
        Cmd::none()
    }

    fn view(&self, model: &Model) -> Widget<Msg> {
        Column::new()
            .padding_all(12)
            .spacing(8)
            .push(Button::new("Open (Ctrl+O)").on_click(Msg::Open))
            .push(Label::new(&model.status))
            .push(
                TextEdit::new(&model.text)
                    .style(|s| s.edit_style(EditStyle::MultiLine))
                    .flex_grow(1.0),
            )
            .into()
    }
}

fn main() {
    std::process::exit(App.run(WindowConfig::new("Text viewer", 640.0, 480.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_preserves_content_on_cancel_or_error() {
        let mut model = Model {
            text: "previous".into(),
            ..Model::default()
        };
        let _ = App.update(Msg::Picked(Ok(None)), &mut model);
        assert_eq!(model.text, "previous");
        let _ = App.update(Msg::Picked(Err(2)), &mut model);
        assert_eq!(model.text, "previous");
        assert!(model.status.contains("0x0002"));
        let _ = App.update(Msg::Loaded(0, Err("invalid UTF-8".into())), &mut model);
        assert_eq!(model.text, "previous");
        assert_eq!(model.status, "invalid UTF-8");
        let _ = App.update(Msg::Loaded(0, Ok("new text".into())), &mut model);
        assert_eq!(model.text, "new text");
    }
}
