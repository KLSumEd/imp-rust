pub mod config {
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
    use std::slice::Iter;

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

    /// An implementation of Result using [ConfigError]()
    pub type Result<T> = std::result::Result<T, ConfigError>;

    #[allow(unused)]
    enum ArgKind {
        Command,
        Subcommand,
        LongOpt,
        ShortOpt,
        Value,
    }

    #[allow(unused)]
    struct Arg {
        literal: String,
        kind: ArgKind,
    }

    struct ArgIter {
        _args: Args,
        _index: isize,
    }

    impl ArgIter {
        fn new(args: Args) -> Self {
            Self {
                _args: args,
                _index: -1,
            }
        }

        #[inline]
        fn check_command(s: String) -> bool {
            match s.as_str() {
                "build" | "test" | "run" => true,
                _ => false,
            }
        }
    }

    impl Iterator for ArgIter {
        type Item = Arg;

        #[allow(unused)]
        fn next(&mut self) -> Option<Arg> {
            self._index += 1;

            let Some(arg) = self._args.next() else {
                return None;
            };

            match self._index {
                1 => todo!(),
                _ => todo!(),
            }

            todo!()
        }
    }

    const COMMANDS: CommandCollection<'static, 2> = CommandCollection::new([
        Command::new("build", &[ArgKind::Value]),
        Command::new("test", &[ArgKind::Value]),
    ]);

    struct CommandCollection<'a, const N: usize> {
        _cmds: [Command<'a>; N],
    }

    #[allow(unused)]
    impl<'a, const N: usize> CommandCollection<'a, N> {
        const fn match_command(&self, s: &str) -> Result<&Command<'a>> {
            use ConfigError::CommandNotRecognised;

            let mut result: Result<&Command<'_>> = Err(CommandNotRecognised);
            let mut i: usize = 0;
            while i < N {
                let cmd: &Command = &self._cmds[i];
                if const_str::equal!(cmd.literal, s) {
                    result = Ok(cmd);
                    break;
                }
                i += 1;
            }

            result
        }

        const fn new(cmds: [Command<'a>; N]) -> CommandCollection<'a, N> {
            CommandCollection { _cmds: cmds }
        }
    }

    #[allow(unused)]
    struct Command<'a> {
        literal: &'a str,
        pattern: &'a [ArgKind],
    }

    #[allow(unused)]
    impl<'a> Command<'a> {
        fn get_pattern_iter(&self) -> Iter<'a, ArgKind> {
            self.pattern.into_iter()
        }

        const fn new(literal: &'a str, pattern: &'a [ArgKind]) -> Self {
            Self { literal, pattern }
        }
    }

    pub fn parse_args() -> Result<()> {
        let mut args: ArgIter = ArgIter::new(env::args());
        args.next();

        Ok(())
    }
}

use config::Result;

pub fn run() -> Result<()> {
    config::parse_args()
}
