use elm_win32::*;

#[derive(Debug, Clone)]
enum Msg {
    Clicked,
}

struct Model {
    clicks: usize,
}

struct ScrollDemo;

impl Program for ScrollDemo {
    type Model = Model;
    type Msg = Msg;

    fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
        (Model { clicks: 0 }, Cmd::none())
    }

    fn update(&self, msg: Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
        match msg {
            Msg::Clicked => model.clicks += 1,
        }
        Cmd::none()
    }

    fn view(&self, model: &Self::Model) -> Widget<Self::Msg> {
        let mut rows = Column::new().spacing(6.0).padding_all(8.0);
        for index in 0..30 {
            rows = rows.push(
                Row::new()
                    .spacing(8.0)
                    .push(Label::new(&format!("Row {index:02}")).width(80.0))
                    .push(TextEdit::new(&format!("value {index}")).width(220.0))
                    .push(
                        Button::new(&format!("#{index}"))
                            .on_click(Msg::Clicked)
                            .width(60.0),
                    ),
            );
        }

        Column::new()
            .padding_all(16.0)
            .spacing(10.0)
            .push(Label::new(
                "ScrollView: wheel over the viewport or drag the scrollbar",
            ))
            .push(ScrollView::new().height(320.0).push(rows))
            .push(Label::new(&format!("Clicks: {}", model.clicks)))
            .into()
    }
}

fn main() {
    ScrollDemo.run(WindowConfig::new("ScrollView", 480.0, 430.0));
}
