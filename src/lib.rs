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
    struct Arg<'a> {
        literal: &'a str,
        kind: ArgKind,
    }

    impl<'a> Arg<'a> {
        const fn new(literal: &'a str, kind: ArgKind) -> Arg<'a> {
            Arg { literal, kind }
        }
    }

    struct ArgIter<'a> {
        _args: &'a mut Args,
        _index: isize,
        _command_pattern: Option<Iter<'a, ArgKind>>,
    }

    impl<'a> ArgIter<'a> {
        const fn new(args: &'a mut Args) -> Self {
            Self {
                _args: args,
                _index: -1,
                _command_pattern: None,
            }
        }

        fn _first(&mut self, s: &str) -> Result<Arg<'a>> {
            let cmd: &Command = COMMANDS.match_command(s)?;
            self._command_pattern = Some(cmd.get_pattern_iter());
            let arg: Arg = cmd.to_arg();

            Ok(arg)
        }
    }

    impl<'a> Iterator for ArgIter<'a> {
        type Item = Result<Arg<'a>>;

        fn next(&mut self) -> Option<Result<Arg<'a>>> {
            self._index += 1;

            let Some(arg) = self._args.next() else {
                return None;
            };
            if self._index == 1 {
                Some(self._first(&arg))
            } else {
                todo!()
            }
        }
    }

    struct Command<'a> {
        literal: &'a str,
        pattern: &'a [ArgKind],
    }

    impl<'a> Command<'a> {
        fn get_pattern_iter(&self) -> Iter<'a, ArgKind> {
            self.pattern.into_iter()
        }

        const fn new(literal: &'a str, pattern: &'a [ArgKind]) -> Self {
            Self { literal, pattern }
        }

        const fn to_arg(&self) -> Arg<'a> {
            Arg::new(self.literal, ArgKind::Command)
        }
    }

    const COMMANDS: CommandCollection<'static, 2> = CommandCollection::new([
        Command::new("build", &[ArgKind::Value]),
        Command::new("test", &[ArgKind::Value]),
    ]);

    struct CommandCollection<'a, const N: usize> {
        _cmds: [Command<'a>; N],
    }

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

    pub fn parse_args<'a>() -> Result<()> {
        let mut env_args: Args = env::args();
        let mut args: ArgIter = ArgIter::new(&mut env_args);
        args.next();

        Ok(())
    }
}

use config::Result;

pub fn run() -> Result<()> {
    config::parse_args()
}
