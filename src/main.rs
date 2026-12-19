mod console_view;
use std::{time::Duration};
use std::io::{stdout, Write};
use crossterm::terminal::{self, disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
use termion::input::TermRead;
use termion::event::Key;
use termion::screen::IntoAlternateScreen;

use crate::console_view::print_view;

/*
The initial structure is loosely based on the
"Build Your Own Text Editor" guide by Paige of
"viewsourcecode.org".

See https://viewsourcecode.org/snaptoken/kilo/
*/
fn main() -> Result<(), std::io::Error> {
    let mut text_lines = Vec::<String>::new();
    let mut current_symbol: i128 = 0;
    let mut current_line: i128 = 0;

    // Create subview
    let mut screen = stdout().into_alternate_screen().unwrap();
    print_view(Vec::<String>::new())?;

    // Enable raw input mode to read one char at a time
    let raw_mode_was_enabled = is_raw_mode_enabled()?;

    if ! raw_mode_was_enabled {
        enable_raw_mode()?
    }

    // Use asynchronous stdin
    let mut stdin = termion::async_stdin().keys();

    // Create initial buffer
    if text_lines.is_empty() {
        text_lines.push(String::from(""));
    }

    // ============================
    // Main loop
    // ============================
    loop {
        if let Some(key) = stdin.next() {
            match key? {
                // Exit
                Key::Char('q') => break,

                // Handle newline
                Key::Char('\n') => {
                    if let Some(current_edit) = text_lines.get_mut(current_line as usize) {
                        let remaining_text = current_edit.split_off(current_symbol as usize);
                        text_lines.insert((current_line as usize) + 1, remaining_text);
                        current_line += 1;
                        current_symbol = 0;
                    }
                },

                // Adding symbol to text
                Key::Char(c) => {
                    if let Some(current_edit) = text_lines.get_mut(current_line as usize) {
                        current_edit.insert(current_symbol as usize, c);
                        current_symbol = current_symbol + 1;

                        // Clear Terminal
                        terminal::Clear(terminal::ClearType::All);

                        // Print all text
                        console_view::print_view(text_lines.clone())?;
                    }
                },
                _ => {} // Ignore other input
            }
            std::thread::sleep(Duration::from_micros(100));
        }

    }

    // Clean up terminal settings
    if ! raw_mode_was_enabled {
        disable_raw_mode()?
    }

    // Exit subview
    screen.flush().unwrap();

    Ok(())
}
