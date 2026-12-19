use termion::{clear::All, cursor::{Goto}, terminal_size};

pub fn print_view(text_lines: Vec<String>) -> Result<(), std::io::Error> {
    print!("{}", Goto(1,1));
    let terminal_size = terminal_size()?;
    print!("{}", All);
    for i in 0..terminal_size.0 {
        match i {
            // Print top bar with "cavity" label
            1 => print!("\x1B[7mc\x1B[0m"), // Escape sequences invert background/foreground
            2 => print!("\x1B[7ma\x1B[0m"), // and reset after
            3 => print!("\x1B[7mv\x1B[0m"),
            4 => print!("\x1B[7mi\x1B[0m"),
            5 => print!("\x1B[7mt\x1B[0m"),
            6 => print!("\x1B[7my\x1B[0m"),
            _ => print!("█"),

        }
    }
    print!("\r\n");
    for line in text_lines {
        print!("{}\r\n", line);
    }
    Ok(())
}
