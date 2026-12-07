use elm_win32::{Button, Canvas, Cmd, Color, Column, Length, Program, Rect, Widget, WindowConfig};

const INITIAL: [f32; 5] = [0.28, 0.70, 0.45, 0.92, 0.58];

#[derive(Clone)]
struct Rotate;

struct Chart;

impl Program for Chart {
    type Model = [f32; INITIAL.len()];
    type Msg = Rotate;

    fn init(&self) -> (Self::Model, Cmd<Rotate>) {
        (INITIAL, Cmd::none())
    }

    fn update(&self, _: Rotate, bars: &mut Self::Model) -> Cmd<Rotate> {
        bars.rotate_right(1);
        Cmd::none()
    }

    fn view(&self, bars: &Self::Model) -> Widget<Rotate> {
        let bars = *bars;
        let chart = Canvas::new(move |paint| {
            let (width, height) = paint.size();
            let slot = width / bars.len() as f32;
            for (index, fraction) in bars.into_iter().enumerate() {
                let bar_height = height * fraction;
                paint.fill_rect(
                    Rect {
                        x: (index as f32 + 0.15) * slot,
                        y: height - bar_height,
                        w: slot * 0.7,
                        h: bar_height,
                    },
                    Color::rgb(37, 99, 235),
                );
            }
        });
        Column::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .padding_all(16)
            .spacing(12)
            .push(Button::new("Rotate bars").on_click(Rotate))
            .push(chart.width(Length::Fill).flex_grow(1.0))
            .into()
    }
}

fn main() {
    std::process::exit(Chart.run(WindowConfig::new("Canvas chart", 520.0, 340.0)));
}
