use codecrafters_shell::{
    builtins::{find_executable_in_path, run_type},
    commands::{Command, SupportedCommands},
    executable::run_external_program,
};
use std::io::{self, Write, stdin};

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

        // if the given pseudo command does not have any arguments we should do nothing but skip
        if let None = command_string {
            continue;
        }
        // here we should improve the flow since we have already checked that the values is not none
        let command_value = command_string.expect("Command should have a value already");

        let command = SupportedCommands::from(command_value);
        let args: Vec<String> = input_parts.into_iter().map(|i| i.to_string()).collect();
        let command = Command::new(command, args.clone());

        match command.directive {
            SupportedCommands::UnsupportedCommand => {
                let path_from_custom_executable = find_executable_in_path(command_value);
                if let Some(_) = path_from_custom_executable {
                    let program_output = run_external_program(&command_value, &args);
                    println!("{}", program_output)
                } else {
                    println!("{}: command not found", command_value)
                }
            }
            SupportedCommands::Echo => {
                println!("{}", command.args.join(" "))
            }
            SupportedCommands::Type => {
                let command_argument = command.args.iter().next();
                if let Some(c) = command_argument {
                    let command_argument = SupportedCommands::from(c);
                    if SupportedCommands::is_builtin(command_argument) {
                        println!("{} is a shell builtin", c)
                    } else {
                        let path = run_type(&c);
                        if let Some(path) = path {
                            println!("{} is {}", c, path)
                        } else {
                            println!("{}: not found", c);
                        }
                    }
                }
            }
            SupportedCommands::Exit => break,
        }
    }
}
