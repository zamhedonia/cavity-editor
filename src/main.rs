mod console_view;
use std::{time::Duration};
use std::io::{stdout, Write};
use crossterm::terminal::{self, disable_raw_mode, enable_raw_mode, is_raw_mode_enabled};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags, PushKeyboardEnhancementFlags};
use crossterm::{execute};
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

    // Create initial buffer
    if text_lines.is_empty() {
        text_lines.push(String::from(""));
    }

    // Enable reading of Modifier keys
    let _ = execute!(
        stdout(),
        PushKeyboardEnhancementFlags(
            KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
        )
    );

    // ============================
    // Main loop
    // ============================
    loop {
        // Trigger loop after either event or passed time
        if event::poll(Duration::from_millis(500))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.kind == KeyEventKind::Press {
                    match (key_event.modifiers, key_event.code) {
                        (KeyModifiers::CONTROL, KeyCode::Char('q')) => {
                            break;
                        },
                        (_, KeyCode::Enter) => {
                            if let Some(current_edit) = text_lines.get_mut(current_line as usize) {
                                let remaining_text = current_edit.split_off(current_symbol as usize);
                                text_lines.insert((current_line as usize) + 1, remaining_text);
                                current_line += 1;
                                current_symbol = 0;
                            }
                        },
                        (_, KeyCode::Backspace) => {
                            if let Some(current_edit) = text_lines.get_mut(current_line as usize) {
                                // Remove symbol in line
                                if current_symbol != 0 {
                                    current_symbol -= current_edit.chars().last().unwrap().len_utf8() as i128;
                                    current_edit.remove((current_symbol) as usize);
                                // Remove newline and go to last line at the end
                                } else if current_line != 0 {
                                    current_symbol = (text_lines.get((current_line - 1) as usize).unwrap().len()) as i128;
                                    current_line -= 1;
                                }
                            }
                        },
                        (_, KeyCode::Char(c)) => {
                            if let Some(current_edit) = text_lines.get_mut(current_line as usize) {
                                current_edit.insert(current_symbol as usize, c);
                                // Advance by one symbol even if the symbol is multiple bytes (e.g. Umlauts)
                                current_symbol += c.len_utf8() as i128;
                            }
                        },
                        _ => {} // Ignore other input
                    }
                }
            }
        }

        // Clear Terminal
        terminal::Clear(terminal::ClearType::All);

        // Print all text
        console_view::print_view(text_lines.clone())?;
    }

    // Clean up terminal settings
    if ! raw_mode_was_enabled {
        disable_raw_mode()?
    }

    // Exit subview
    screen.flush().unwrap();

    Ok(())
}
