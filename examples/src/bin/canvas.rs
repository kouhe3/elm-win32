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

    fn update(&self, _: Rotate, values: &mut Self::Model) -> Cmd<Rotate> {
        values.rotate_right(1);
        Cmd::none()
    }

    fn view(&self, values: &Self::Model) -> Widget<Rotate> {
        let values = *values;
        let chart = Canvas::new(move |paint| {
            const MARGIN: f32 = 18.0;
            const TOP: f32 = 42.0;
            const MARKER: f32 = 6.0;
            let ink = Color::rgb(37, 99, 235);
            let (width, height) = paint.size();
            paint.draw_text((MARGIN, 10.0), "趋势 / Trend", Color::BLACK);
            let right = width - MARGIN;
            let bottom = height - MARGIN;
            if right <= MARGIN || bottom <= TOP {
                return;
            }
            paint.stroke_line((MARGIN, bottom), (right, bottom), 1.0, Color::GRAY);
            let points = values.map(|value| bottom - value * (bottom - TOP));
            let dx = (right - MARGIN) / (points.len() - 1) as f32;
            let mut previous = None;
            for (index, y) in points.into_iter().enumerate() {
                let x = MARGIN + index as f32 * dx;
                if let Some(from) = previous {
                    paint.stroke_line(from, (x, y), 2.0, ink);
                }
                paint.fill_rect(
                    Rect {
                        x: x - MARKER / 2.0,
                        y: y - MARKER / 2.0,
                        w: MARKER,
                        h: MARKER,
                    },
                    ink,
                );
                previous = Some((x, y));
            }
        });
        Column::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .padding_all(16)
            .spacing(12)
            .push(Button::new("Rotate data").on_click(Rotate))
            .push(chart.width(Length::Fill).flex_grow(1.0))
            .into()
    }
}

fn main() {
    std::process::exit(Chart.run(WindowConfig::new("Canvas chart", 520.0, 340.0)));
}
