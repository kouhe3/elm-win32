//! Overview of the controls that the other examples do not cover:
//! RichEdit, ListView, TreeView, ProgressBar, StatusBar, ScrollBar, UpDown
//! and Image. The bitmap is generated at startup so the example has no asset
//! dependency.

use elm_win32::*;
use std::path::PathBuf;

#[derive(Debug, Clone)]
enum Msg {
    RichChanged(String),
    RowSelected(usize),
    NodeSelected(usize),
    ScrollChanged(i32),
    SpinChanged(i32),
}

struct Model {
    rich: String,
    row: Option<usize>,
    node: Option<usize>,
    scroll: i32,
    spin: i32,
    image: PathBuf,
}

impl Model {
    fn status(&self) -> String {
        format!(
            "ListView row: {} | TreeView node: {} | scroll: {} | spin: {}",
            display_index(self.row),
            display_index(self.node),
            self.scroll,
            self.spin
        )
    }
}

fn display_index(index: Option<usize>) -> String {
    index
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn tree_nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::new("Application")
            .child(TreeNode::new("Window"))
            .child(
                TreeNode::new("Controls")
                    .child(TreeNode::new("ListView"))
                    .child(TreeNode::new("TreeView")),
            ),
        TreeNode::new("Documents"),
        TreeNode::new("Images"),
    ]
}

/// Write a 64x64 24-bit BMP: `Image` only decodes BMP through `LoadImage`.
fn write_sample_bmp() -> std::io::Result<PathBuf> {
    const SIZE: u32 = 64;
    let row_bytes = (SIZE * 3).div_ceil(4) * 4;
    let pixel_bytes = row_bytes * SIZE;
    let file_size = 14 + 40 + pixel_bytes;
    let path = std::env::temp_dir().join(format!("elm-win32-controls-{}.bmp", std::process::id()));

    let mut data = Vec::with_capacity(file_size as usize);
    data.extend_from_slice(b"BM");
    data.extend_from_slice(&file_size.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&54u32.to_le_bytes());
    data.extend_from_slice(&40u32.to_le_bytes());
    data.extend_from_slice(&(SIZE as i32).to_le_bytes());
    data.extend_from_slice(&(SIZE as i32).to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&24u16.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&pixel_bytes.to_le_bytes());
    data.extend_from_slice(&2835u32.to_le_bytes());
    data.extend_from_slice(&2835u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    for y in 0..SIZE {
        for x in 0..SIZE {
            let red = (x * 255 / (SIZE - 1)) as u8;
            let green = (y * 255 / (SIZE - 1)) as u8;
            let blue = if ((x / 8) + (y / 8)) & 1 == 0 {
                200
            } else {
                60
            };
            data.extend_from_slice(&[blue, green, red]);
        }
        data.resize(data.len() + (row_bytes - SIZE * 3) as usize, 0);
    }

    std::fs::write(&path, data)?;
    Ok(path)
}

struct Controls;

impl Program for Controls {
    type Model = Model;
    type Msg = Msg;

    fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
        let image = write_sample_bmp().expect("write sample bitmap");
        (
            Model {
                rich: "RichEdit: multi-line text, selection and scrolling.\nEditing reports \
                       the full text through on_change."
                    .to_string(),
                row: None,
                node: None,
                scroll: 40,
                spin: 40,
                image,
            },
            Cmd::none(),
        )
    }

    fn update(&self, msg: Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
        match msg {
            Msg::RichChanged(text) => model.rich = text,
            Msg::RowSelected(row) => {
                model.row = Some(row);
                model.scroll = (20 + row as i32 * 25).min(100);
            }
            Msg::NodeSelected(node) => model.node = Some(node),
            Msg::ScrollChanged(position) => model.scroll = position,
            Msg::SpinChanged(value) => model.spin = value,
        }
        Cmd::none()
    }

    fn view(&self, model: &Self::Model) -> Widget<Self::Msg> {
        let rows: [&[&str]; 3] = [
            &["Alpha", "120", "ready"],
            &["Beta", "80", "running"],
            &["Gamma", "240", "idle"],
        ];
        let mut list = ListView::new(&[("Name", 140.0), ("Size", 80.0), ("State", 100.0)])
            .rows(&rows)
            .on_select(Msg::RowSelected);
        if let Some(row) = model.row {
            list = list.selected(row);
        }

        let mut tree = TreeView::new();
        for node in tree_nodes() {
            tree = tree.push(node);
        }
        tree = tree.on_select(Msg::NodeSelected);
        if let Some(node) = model.node {
            tree = tree.selected(node);
        }

        Column::new()
            .padding_all(16.0)
            .spacing(10.0)
            .push(
                Row::new()
                    .spacing(16.0)
                    .push(
                        Column::new()
                            .flex_grow(1.0)
                            .spacing(6.0)
                            .push(Label::new("ListView (report mode)"))
                            .push(list.width(Length::Fill).height(140.0))
                            .push(Label::new("RichEdit"))
                            .push(
                                RichEdit::new(&model.rich)
                                    .on_change(Msg::RichChanged)
                                    .height(80.0),
                            ),
                    )
                    .push(
                        Column::new()
                            .flex_grow(1.0)
                            .spacing(6.0)
                            .push(Label::new("TreeView"))
                            .push(tree.width(Length::Fill).height(140.0))
                            .push(Label::new("Image (generated BMP)"))
                            .push(
                                Image::from_file(model.image.to_string_lossy())
                                    .width(64.0)
                                    .height(64.0)
                                    .tooltip("A 64x64 checkerboard bitmap written at startup"),
                            ),
                    ),
            )
            .push(Label::new("ProgressBar / ScrollBar / UpDown"))
            .push(
                Row::new()
                    .spacing(12.0)
                    .align_items(Align::Center)
                    .push(
                        ProgressBar::new()
                            .value(model.scroll)
                            .width(180.0)
                            .height(18.0),
                    )
                    .push(
                        ScrollBar::horizontal()
                            .range(0, 100)
                            .value(model.scroll)
                            .on_change(Msg::ScrollChanged)
                            .width(160.0)
                            .height(18.0),
                    )
                    .push(
                        UpDown::new(0, 100, model.spin)
                            .on_change(Msg::SpinChanged)
                            .width(48.0)
                            .height(24.0),
                    ),
            )
            .push(
                StatusBar::new(&model.status())
                    .width(Length::Fill)
                    .height(24.0),
            )
            .into()
    }
}

fn main() {
    Controls.run(WindowConfig::new(
        "Controls: RichEdit, ListView, TreeView, Image",
        920.0,
        620.0,
    ));
}
