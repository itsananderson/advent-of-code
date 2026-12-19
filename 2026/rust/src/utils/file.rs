pub fn read_file(path: &str) -> Result<String, std::io::Error> {
    println!("Reading file: {}", path);
    std::fs::read_to_string(path)
}

pub fn read_file_lines(path: &str) -> Result<Vec<String>, std::io::Error> {
    let content = std::fs::read_to_string(path)?;
    Ok(content.lines().map(|line| line.to_string()).collect())
}
