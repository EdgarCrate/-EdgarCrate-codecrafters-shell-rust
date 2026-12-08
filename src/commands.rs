#[derive(PartialEq)]
pub enum SupportedCommands {
    Exit,
    Echo,
    Type,
    UnsupportedCommand,
}

impl SupportedCommands {
    pub fn from(c: &str) -> SupportedCommands {
        match c {
            "echo" => SupportedCommands::Echo,
            "exit" => SupportedCommands::Exit,
            "type" => SupportedCommands::Type,
            _ => SupportedCommands::UnsupportedCommand,
        }
    }
    pub fn is_builtin(command: SupportedCommands) -> bool {
        if command == SupportedCommands::UnsupportedCommand {
            return false;
        }
        return true;
    }
}

pub struct Command {
    pub directive: SupportedCommands,
    pub args: Vec<String>,
}

impl Command {
    pub fn new(directive: SupportedCommands, args: Vec<String>) -> Self {
        Command { directive, args }
    }
}
