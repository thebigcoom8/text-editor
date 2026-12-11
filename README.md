# Text Editor

A simple terminal-based text editor written in Rust.

## Run

Open a file:

```sh
cargo run -- path/to/file.txt
```

Or start with a blank buffer:

```sh
cargo run
```

## Controls

- Arrow keys: move the cursor
- Type: insert text
- Enter: start a new line
- Backspace / Delete: delete text
- Ctrl+N: start a new file
- Ctrl+S: save (enter a filename for a new file)
- Esc, Ctrl+Q, or Ctrl+C: quit

Long lines wrap to fit the editor pane.
