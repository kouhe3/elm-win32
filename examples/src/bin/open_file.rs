use elm_win32::{
    Button, Cmd, Column, EditStyle, KeyCombination, Label, Program, Row, TextEdit, Widget,
    WindowConfig,
};
use std::path::PathBuf;

const FILTERS: &[(&str, &str)] = &[("Text files", "*.txt;*.log"), ("All files", "*.*")];
const CTRL: u8 = 2;
const SHIFT: u8 = 4;

#[derive(Clone)]
enum Msg {
    Open,
    OpenConfirmed(bool),
    OpenPicked(Result<Option<PathBuf>, u32>),
    Loaded(PathBuf, Result<String, String>),
    Edited(String),
    Save,
    SaveAs,
    SavePicked(Result<Option<PathBuf>, u32>),
    Saved(PathBuf, u64, Result<(), String>),
    Close,
    CloseConfirmed(bool),
}

#[derive(Default)]
struct Model {
    text: String,
    path: Option<PathBuf>,
    status: String,
    revision: u64,
    saved_revision: u64,
    busy: bool,
    reading: bool,
    crlf: bool,
}

impl Model {
    fn dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    fn open(&mut self) -> Cmd<Msg> {
        self.busy = true;
        Cmd::open_file("Open text file", FILTERS, Msg::OpenPicked)
    }

    fn save_as(&mut self) -> Cmd<Msg> {
        self.busy = true;
        Cmd::save_file("Save text file as", FILTERS, Msg::SavePicked)
    }

    fn write(&mut self, path: PathBuf) -> Cmd<Msg> {
        self.busy = true;
        self.status = format!("Saving {}…", path.display());
        let revision = self.revision;
        let text = self.text.clone();
        let crlf = self.crlf;
        Cmd::perform(move || {
            let text = if !crlf && text.contains("\r\n") {
                text.replace("\r\n", "\n")
            } else {
                text
            };
            let result =
                std::fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()));
            Msg::Saved(path, revision, result)
        })
    }
}

struct App;

impl Program for App {
    type Model = Model;
    type Msg = Msg;

    fn init(&self) -> (Model, Cmd<Msg>) {
        (Model::default(), Cmd::none())
    }

    fn close_msg(&self) -> Option<Msg> {
        Some(Msg::Close)
    }

    fn shortcuts(&self) -> Vec<(KeyCombination, Msg)> {
        vec![
            (KeyCombination::new(b'O', CTRL), Msg::Open),
            (KeyCombination::new(b'S', CTRL), Msg::Save),
            (KeyCombination::new(b'S', CTRL | SHIFT), Msg::SaveAs),
        ]
    }

    fn update(&self, msg: Msg, model: &mut Model) -> Cmd<Msg> {
        match msg {
            Msg::Open | Msg::Save | Msg::SaveAs | Msg::Close if model.busy => {}
            Msg::Open if model.dirty() => {
                model.busy = true;
                return Cmd::confirm(
                    "Open another file?",
                    "Opening another file will discard unsaved edits.",
                    Msg::OpenConfirmed,
                );
            }
            Msg::Open | Msg::OpenConfirmed(true) => return model.open(),
            Msg::OpenPicked(Ok(Some(path))) => {
                model.reading = true;
                model.status = format!("Reading {}…", path.display());
                return Cmd::perform(move || {
                    let result = std::fs::read_to_string(&path)
                        .map_err(|error| format!("{}: {error}", path.display()))
                        .and_then(|text| {
                            if text.contains('\0') {
                                Err(format!("{}: text contains NUL characters", path.display()))
                            } else {
                                Ok(text)
                            }
                        });
                    Msg::Loaded(path, result)
                });
            }
            Msg::Loaded(path, result) => {
                model.busy = false;
                model.reading = false;
                match result {
                    Ok(text) => {
                        model.crlf = text.contains("\r\n");
                        model.text = text.replace("\r\n", "\n").replace('\n', "\r\n");
                        model.path = Some(path);
                        model.saved_revision = model.revision;
                        model.status.clear();
                    }
                    Err(error) => model.status = error,
                }
            }
            Msg::Edited(text) => {
                if model.text != text {
                    model.text = text;
                    model.revision += 1;
                }
            }
            Msg::Save => {
                return match model.path.clone() {
                    Some(path) => model.write(path),
                    None => model.save_as(),
                };
            }
            Msg::SaveAs => return model.save_as(),
            Msg::SavePicked(Ok(Some(path))) => return model.write(path),
            Msg::Saved(path, revision, result) => {
                model.busy = false;
                match result {
                    Ok(()) => {
                        model.path = Some(path);
                        model.saved_revision = revision;
                        model.status.clear();
                    }
                    Err(error) => model.status = error,
                }
            }
            Msg::OpenPicked(Err(code)) | Msg::SavePicked(Err(code)) => {
                model.busy = false;
                model.status = format!("File picker failed (0x{code:04X})");
            }
            Msg::OpenConfirmed(false)
            | Msg::OpenPicked(Ok(None))
            | Msg::SavePicked(Ok(None))
            | Msg::CloseConfirmed(false) => model.busy = false,
            Msg::Close if model.dirty() => {
                model.busy = true;
                return Cmd::confirm(
                    "Close editor?",
                    "Discard unsaved edits?",
                    Msg::CloseConfirmed,
                );
            }
            Msg::Close | Msg::CloseConfirmed(true) => return Cmd::quit(0),
        }
        Cmd::none()
    }

    fn view(&self, model: &Model) -> Widget<Msg> {
        let name = model
            .path
            .as_deref()
            .map_or_else(|| "Untitled".into(), |path| path.display().to_string());
        let dirty = if model.dirty() { " (unsaved)" } else { "" };
        Column::new()
            .padding_all(12)
            .spacing(8)
            .push(
                Row::new()
                    .spacing(8)
                    .push(
                        Button::new("Open (Ctrl+O)")
                            .on_click(Msg::Open)
                            .enabled(!model.busy),
                    )
                    .push(
                        Button::new("Save (Ctrl+S)")
                            .on_click(Msg::Save)
                            .enabled(!model.busy),
                    )
                    .push(
                        Button::new("Save As (Ctrl+Shift+S)")
                            .on_click(Msg::SaveAs)
                            .enabled(!model.busy),
                    ),
            )
            .push(Label::new(&format!("{name}{dirty}")))
            .push(Label::new(&model.status))
            .push(
                TextEdit::new(&model.text)
                    .style(|s| s.edit_style(EditStyle::MultiLine))
                    .on_change(Msg::Edited)
                    .enabled(!model.reading)
                    .flex_grow(1.0),
            )
            .into()
    }
}

fn main() {
    std::process::exit(App.run(WindowConfig::new("Text editor", 640.0, 480.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_preserves_content_on_cancel_or_error() {
        let mut model = Model::default();
        let _ = App.update(Msg::Edited("previous".into()), &mut model);
        let _ = App.update(Msg::OpenConfirmed(true), &mut model);
        let _ = App.update(Msg::OpenPicked(Ok(None)), &mut model);
        assert_eq!(model.text, "previous");
        assert!(model.dirty());
        let _ = App.update(Msg::OpenConfirmed(true), &mut model);
        let path = PathBuf::from("invalid.txt");
        let _ = App.update(Msg::OpenPicked(Ok(Some(path.clone()))), &mut model);
        let _ = App.update(Msg::Loaded(path, Err("invalid UTF-8".into())), &mut model);
        assert_eq!(model.text, "previous");
        assert!(model.dirty());
        assert_eq!(model.status, "invalid UTF-8");
    }

    #[test]
    fn save_cancel_and_write_failure_preserve_document() {
        let original = PathBuf::from("original.txt");
        let mut model = Model {
            path: Some(original.clone()),
            ..Model::default()
        };
        let _ = App.update(Msg::Edited("draft".into()), &mut model);
        let _ = App.update(Msg::SaveAs, &mut model);
        let _ = App.update(Msg::SavePicked(Ok(None)), &mut model);
        assert_eq!(model.path.as_ref(), Some(&original));
        assert_eq!(model.text, "draft");
        assert!(model.dirty());
        let _ = App.update(Msg::SaveAs, &mut model);
        let path = PathBuf::from("new.txt");
        let _ = App.update(Msg::SavePicked(Ok(Some(path.clone()))), &mut model);
        let revision = model.revision;
        let _ = App.update(
            Msg::Saved(path, revision, Err("access denied".into())),
            &mut model,
        );
        assert_eq!(model.path.as_ref(), Some(&original));
        assert_eq!(model.text, "draft");
        assert!(model.dirty());
        assert_eq!(model.status, "access denied");

        let _ = App.update(Msg::Save, &mut model);
        assert!(model.status.contains("original.txt"));
        let _ = App.update(Msg::Saved(original.clone(), revision, Ok(())), &mut model);
        assert_eq!(model.path.as_ref(), Some(&original));
        assert_eq!(model.text, "draft");
        assert!(!model.dirty());
    }

    #[test]
    fn only_the_written_revision_is_marked_saved() {
        let path = PathBuf::from("保存.txt");
        let mut model = Model::default();
        let _ = App.update(Msg::Edited("first".into()), &mut model);
        let _ = App.update(Msg::SaveAs, &mut model);
        let _ = App.update(Msg::SavePicked(Ok(Some(path.clone()))), &mut model);
        let revision = model.revision;
        let _ = App.update(Msg::Edited("second".into()), &mut model);
        let _ = App.update(Msg::Saved(path.clone(), revision, Ok(())), &mut model);
        assert_eq!(model.path.as_ref(), Some(&path));
        assert_eq!(model.text, "second");
        assert!(model.dirty());
        let _ = App.update(Msg::Save, &mut model);
        let revision = model.revision;
        let _ = App.update(Msg::Saved(path, revision, Ok(())), &mut model);
        assert!(!model.dirty());
    }
}
