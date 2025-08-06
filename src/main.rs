use checkers_fen::{parser::Parser as FenParser, validator::validate};
use clap::Parser;

/// Simple program to parse a checkers FEN string
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// FEN string to parse
    fen: String,
}

fn main() {
    let args = Args::parse();
    let mut parser = FenParser::new(&args.fen);
    match parser.parse() {
        Ok(fen) => match validate(&fen) {
            Ok(_) => println!("ok"),
            Err(e) => eprintln!("Validation Error: {}", e),
        },
        Err(e) => eprintln!("Parse Error: {}", e),
    }
}
