use mote::{App, Color, backgroud_color::BackgroundColor};

fn main() {
    let mut app = App::new();

    app.insert_resource(BackgroundColor {
        color: Color::from_rgb(0.0, 0.0, 0.0),
    });
    app.run();
}
