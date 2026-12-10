use std::io::{self, Write};

fn read_input(prompt: &str) -> io::Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_owned())
}

fn main() -> io::Result<()> {
    loop {
        println!("======== Rshell ========");
        println!("1/ Open website");
        println!("2/ Open file");
        println!("3/ about");
        println!("4/ Exit");

        match read_input("Choose an option: ")?.as_str() {
            "1" => {
                let url = read_input("Enter a website URL: ")?;
                if let Err(error) = open::that(&url) {
                    eprintln!("Could not open website: {error}");
                }
            }
            "2" => {
                let path = read_input("Enter the file path: ")?;
                if let Err(error) = open::that(&path) {
                    eprintln!("Could not open file: {error}");
                }
            }
            "3" => {
                println!("Rshell - A simple shell for opening websites and files");
                println!("By: GhanmiAdam");
            }
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option"),
        }
    }

    Ok(())
}