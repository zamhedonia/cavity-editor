pub fn print_view(text_lines: Vec<String>) -> Result<(), std::io::Error> {
    for line in text_lines {
        println!("{}", line);
    }
    Ok(())
}
