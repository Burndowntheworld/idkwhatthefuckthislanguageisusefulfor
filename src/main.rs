pub mod ast;
pub mod lexer;
pub mod parser;
pub mod interpreter;

use idkwhatthefuckthislanguageisusefulfor::lexer::Lexer;
use idkwhatthefuckthislanguageisusefulfor::parser::Parser;
use idkwhatthefuckthislanguageisusefulfor::interpreter::Interpreter;

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 2 {
        match args[1].as_str() {
            "--help" | "-h" => {
                println!("!idkwhatthefuckthislanguageisusefulfor");
                println!("A programming language with questionable practical value.");
                println!();
                println!("Usage:");
                println!("  idkwtftliuf <file.idkwtftliuf>");
                println!();
                println!("Options:");
                println!("  -h, --help       Show this help message");
                println!("  -V, --version    Show version information");
                return;
            }
            "--version" | "-V" => {
                println!("!idkwhatthefuckthislanguageisusefulfor v0.1.0");
                return;
            }
            _ => {}
        }
    }

    if args.len() != 2 {
        eprintln!(
            "!idkwhatthefuckthislanguageisusefulfor v0.1.0"
        );
        eprintln!("Usage: idkwtftliuf <file.idkwtftliuf>");
        process::exit(1);
    }

    let filename = &args[1];

    if !filename.ends_with(".idkwtftliuf") {
        eprintln!("Error: Expected a .idkwtftliuf file.");
        process::exit(1);
    }

    let source = match fs::read_to_string(filename) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("File error: {}", error);
            process::exit(1);
        }
    };

    // Lexing
    let mut lexer = Lexer::new(&source);

    let tokens = match lexer.tokenize() {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("\nLexer Error:");
            eprintln!("  --> {}: {}", filename, error);
            process::exit(1);
        }
    };

    // Parsing
    let mut parser = Parser::new(tokens);

    let program = match parser.parse() {
        Ok(program) => program,
        Err(error) => {
            eprintln!("\nParser Error:");
            eprintln!("  --> {}: {}", filename, error);
            process::exit(1);
        }
    };

    // Execution
    let interpreter = Interpreter::new();
    interpreter.execute(&program);
}