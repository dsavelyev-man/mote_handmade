use mote::{App, Color, Mesh, backgroud_color::BackgroundColor};

fn main() {
    let mut app = App::new();

    app.insert_resource(BackgroundColor {
        color: Color::from_rgb(0.0, 0.0, 0.0),
    });
    app.spawn(Mesh::new());

    app.spawn(Mesh::new2());
    app.run();
}
