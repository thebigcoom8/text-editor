mod buffer;
mod ui;

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1);
    let buffer = match path {
        Some(path) => buffer::Buffer::open(path)?,
        None => buffer::Buffer::default(),
    };

    ui::run(buffer)
}
