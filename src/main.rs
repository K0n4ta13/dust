use dust::{Parser, SymbolTable, Ui, semantic, tokenize};
use ratatui::prelude::*;
use std::{env, io::Write, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => run_editor(),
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

    fn run_editor() {
        let mut term = ratatui::init();
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1)].as_ref());
        term.draw(|f| {
            let chunks = layout.split(f.area());
            f.render_widget(Ui, chunks[0]);
        })
        .unwrap();

        std::thread::sleep(std::time::Duration::from_secs(5));
        ratatui::restore();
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
