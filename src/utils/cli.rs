mod cli {
    use std::env;
    use std::process;

    pub struct CommandLineArgs {
        pub command: String,
        pub parameters: Vec<String>,
    }

    pub fn parse_args() -> CommandLineArgs {
        let args: Vec<String> = env::args().collect();
        if args.len() < 2 {
            display_usage();
            process::exit(1);
        }
        let command = args[1].clone();
        let parameters = args[2..].to_vec();
        CommandLineArgs { command, parameters }
    }

    pub fn display_usage() {
        println!("Usage: myapp <command> [parameters]");
        println!("Commands:");
        println!("  command1 - Description for command1");
        println!("  command2 - Description for command2");
    }
}