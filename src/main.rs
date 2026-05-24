use chrono;
use owo_colors::OwoColorize;
use std::fs::{self, OpenOptions};
use std::io::Write;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    const EMPTY: &str = "";
    if args.len() > 1 {
        match args[1].as_str() {
            "clean" => match fs::write("notes.txt", EMPTY) {
                Ok(_) => println!("Successful cleaning"),
                Err(err) => println!("Error: {}", err),
            },
            "list" => {
                match fs::read_to_string("notes.txt") {
                    Ok(content) => {
                        if content.is_empty() {
                            println!("The list is empty");
                        } else {
                            println!("{}", content);
                        }
                    }
                    Err(err) => println!("Error: {}", err),
                };
            }
            "delete" => {
                if !fs::exists("notes.txt")? {
                    println!("notes.txt doesn't exists");
                } else {
                    fs::remove_file("notes.txt")?;
                }
            }
            "-v" | "--version" => {
                println!("TNote v0.0.1 author: nucleon(@nucleonit) on GitHub");
            }
            "-h" | "--help" => {
                println!(
                    "{}{}{}{}{}",
                    "clean          - clears the notes.txt file\n",
                    "list           - view all notes\n",
                    "delete         - deleting the notes.txt\n",
                    "-v / --version - view program version\n",
                    "<note>         - add the note",
                );
            }
            _ => {
                let mut file = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("notes.txt")?;
                let note_txt = args[1..].join(" ");
                let now = chrono::Local::now();
                let note_time = now.format("[%Y-%m-%d %H:%M:%S]").to_string();
                match writeln!(file, "{}: {}", note_time, note_txt) {
                    Ok(_) => println!("Information successfully recorded"),
                    Err(err) => println!("Error: {}", err),
                };
            }
        }
    } else {
        println!(
            "For supporting documentation use {} or {}",
            "tnote -h".underline(),
            "tnote --help".underline()
        )
    }
    Ok(())
}
