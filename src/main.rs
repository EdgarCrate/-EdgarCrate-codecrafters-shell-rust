use std::io::{self, Write, stdin};

use crate::SupportedCommands::UnsupportedCommand;

#[derive(PartialEq)]
enum SupportedCommands {
    Exit,
    Echo,
    Type,
    UnsupportedCommand,
}

impl SupportedCommands {
    fn from(c: &str) -> SupportedCommands {
        match c {
            "echo" => SupportedCommands::Echo,
            "exit" => SupportedCommands::Exit,
            "type" => SupportedCommands::Type,
            _ => SupportedCommands::UnsupportedCommand,
        }
    }
    fn is_builtin(command: SupportedCommands) -> bool {
        if command == UnsupportedCommand {
            return false;
        }
        return true;
    }
}

fn main() {
    loop {
        print!("$ ");
        // we flush the buffer after the print because if not, the next print will be in the same line
        io::stdout().flush().unwrap();
        let mut user_input = String::new();
        // when pressing enter the readline add "\n" to the string, thus we need to remove it
        stdin()
            .read_line(&mut user_input)
            .expect("An error ocurred while reading the input");

        let user_input = user_input.trim();
        let mut input_parts = user_input.split_whitespace();
        let command_string = input_parts.next();
        if let None = command_string {
            continue;
        }
        let command_value = command_string.expect("Command should have a value already");
        let command = SupportedCommands::from(command_value);
        let args: Vec<&str> = input_parts.collect();

        match command {
            SupportedCommands::UnsupportedCommand => {
                println!("{}: command not found", command_value)
            }
            SupportedCommands::Echo => {
                println!("{}", args.join(" "))
            }
            SupportedCommands::Type => {
                let command_argument = args.iter().next();
                if let Some(c) = command_argument {
                    let command_argument = SupportedCommands::from(c);
                    if SupportedCommands::is_builtin(command_argument) {
                        println!("{} is a shell builtin", c)
                    } else {
                        println!("{}: not found", c)
                    }
                }
            }
            SupportedCommands::Exit => break,
        }
    }
}
