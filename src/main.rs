fn main() -> iced::Result {
    iced::run(MyApp::update, MyApp::view)
}

type Message = ();

#[derive(Default)]
struct MyApp;

impl MyApp {
    fn update(&mut self, _message: Message) {}

    fn view(&self) -> iced::Element<'_, Message> {
        "Hello World!".into()
    }
}
