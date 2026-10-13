#[allow(unused)]
mod config {
    // TODO:
    //     1. Parse args
    //     2. Validate Values
    //     3. Save to Struct

    // IMP will compile a project from a dir
    // dir must have a specific structure
    // structure is specified in the first line of each file
    // there must be some root
    // ** SEE: /home/klsumed/Documents/obsidian/Obsidian Vault/Other/Projects
    //          /Immortal Editor/example-code/ **

    use std::env::{self, Args};
    use std::error::Error;
    use std::fmt::{self, Display, Formatter};

    #[derive(Debug)]
    pub enum ConfigError {
        CommandNotFound,
        CommandNotRecognised,
    }

    impl Display for ConfigError {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            write!(f, "")
        }
    }

    impl Error for ConfigError {}

    pub fn parse_args() -> Result<(), ConfigError> {
        let mut args: Args = env::args();
        let command: String = args.next().expect("no command given");
        Ok(())
    }
}

use config::ConfigError;

pub fn run() -> Result<(), ConfigError> {
    config::parse_args()
}
