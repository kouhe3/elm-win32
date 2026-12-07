use elm_win32::*;

#[derive(Debug, Clone)]
enum Msg {
    Date(u16, u16, u16),
    HotKey(KeyCombination),
    Address([u8; 4]),
    Link(usize),
}

struct Model {
    date: (u16, u16, u16),
    hotkey: KeyCombination,
    address: [u8; 4],
    link: Option<usize>,
}

struct NewControls;

impl Program for NewControls {
    type Model = Model;
    type Msg = Msg;

    fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
        (
            Model {
                date: (2026, 12, 7),
                hotkey: KeyCombination::new(0x41, 2),
                address: [192, 168, 1, 20],
                link: None,
            },
            Cmd::none(),
        )
    }

    fn update(&self, msg: Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
        match msg {
            Msg::Date(year, month, day) => model.date = (year, month, day),
            Msg::HotKey(hotkey) => model.hotkey = hotkey,
            Msg::Address(address) => model.address = address,
            Msg::Link(index) => model.link = Some(index),
        }
        Cmd::none()
    }

    fn view(&self, model: &Self::Model) -> Widget<Self::Msg> {
        let [a, b, c, d] = model.address;
        let link = match model.link {
            Some(index) => index.to_string(),
            None => "none".to_string(),
        };
        Column::new()
            .padding_all(16.0)
            .spacing(12.0)
            .push(
                Row::new()
                    .spacing(24.0)
                    .push(
                        Column::new()
                            .spacing(8.0)
                            .push(Label::new("MonthCalendar"))
                            .push(
                                MonthCalendar::new()
                                    .value(model.date.0, model.date.1, model.date.2)
                                    .on_select(Msg::Date)
                                    .width(220.0)
                                    .height(180.0),
                            )
                            .push(Label::new(&format!(
                                "Picked: {}/{}/{}",
                                model.date.0, model.date.1, model.date.2
                            ))),
                    )
                    .push(
                        Column::new()
                            .flex_grow(1.0)
                            .spacing(8.0)
                            .push(Label::new("HotKey"))
                            .push(
                                HotKey::new()
                                    .hotkey(model.hotkey)
                                    .on_change(Msg::HotKey)
                                    .width(160.0)
                                    .tooltip("Press a key combination"),
                            )
                            .push(Label::new(&format!(
                                "HotKey: vk=0x{:02X} mod=0x{:02X}",
                                model.hotkey.virtual_key, model.hotkey.modifiers
                            )))
                            .push(Label::new("IpAddress"))
                            .push(
                                IpAddress::new()
                                    .value(model.address)
                                    .on_change(Msg::Address)
                                    .width(200.0)
                                    .tooltip("IPv4 address"),
                            )
                            .push(Label::new(&format!("IP: {a}.{b}.{c}.{d}")))
                            .push(Label::new("SysLink"))
                            .push(
                                SysLink::new("Click <a href=\"#\">this link</a>")
                                    .on_link_click(Msg::Link)
                                    .width(220.0),
                            )
                            .push(Label::new(&format!("Link index: {link}")))
                            .push(Label::new("CommandLink"))
                            .push(
                                Button::new("Open settings")
                                    .style(|s| s.button_style(ButtonStyle::CommandLink))
                                    .width(220.0)
                                    .height(56.0),
                            )
                            .push(
                                Button::new("Hover me for a tooltip")
                                    .tooltip("Tooltip from elm-win32")
                                    .width(220.0)
                                    .height(28.0),
                            ),
                    ),
            )
            .push(Label::new("New controls smoke test").width(Length::Fill))
            .into()
    }
}

fn main() {
    NewControls.run(WindowConfig::new("New Controls", 640.0, 470.0));
}
