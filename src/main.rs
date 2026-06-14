use std::io::{self, Write};
mod expr;
mod kb;
mod nlp;
use kb::KB;
use nlp::interpret;

fn main() {
    let mut kb = KB::new();
    let mut input = String::new();
    println!("Modus Ponens Started");
    loop {
        print!(">> ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let trimmed = input.trim().to_lowercase();
        match trimmed.as_str() {
            "show kb" => kb.show(),
            q if q.contains('?') => {
                let query = q.replace('?', "");
                match interpret(&query) {
                    Ok(expr) => println!("{}", kb.derives(&expr)),
                    Err(e) => println!("error: {}", e),
                }
            }
            _ => match interpret(trimmed.as_str()) {
                Ok(expr) => {
                    kb.insert(expr);
                    println!("added to KB");
                }
                Err(e) => println!("error: {}", e),
            },
        }
    }
}
