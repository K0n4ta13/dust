use dust::{Parser, SymbolTable, semantic, tokenize};
use std::{env, io::Write, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => run_prompt(),
        2 => run_file(&args[1]),
        _ => {
            println!("Usage: rlox [script]");
            process::exit(65);
        }
    }

    fn run_file(script: &str) {
        let source = std::fs::read_to_string(script).expect("file not found");
        run(&source);
    }

    fn run_prompt() {
        let stdin = std::io::stdin();
        let mut stdout = std::io::stdout();
        let mut line = String::new();

        loop {
            write!(stdout, "> ").unwrap();
            stdout.flush().unwrap();
            match stdin.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => run(&line),
                Err(_) => write!(stdout, "error").unwrap(),
            }
            line.clear();
        }
    }

    fn run(source: &str) {
        let tokens = tokenize(source).collect::<Result<Vec<_>, _>>().unwrap();
        let ast = Parser::new(tokens).parse().unwrap();
        let mut symbol_table = SymbolTable::new();
        if let Err(errors) = semantic(&ast, &mut symbol_table) {
            errors.iter().for_each(|err| println!("{err}"));
        }
        println!("{symbol_table:#?}");
    }
}
