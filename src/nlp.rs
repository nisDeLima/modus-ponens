use crate::expr::Expr;

pub fn interpret(s: &str) -> Result<Expr, String> {
    let tokens: Vec<&str> = s.split_whitespace().collect();
    if tokens.is_empty() {
        return Err(String::from("empty input"));
    }
    let mut i = 0;
    parse_expr(&tokens, &mut i)
}

fn parse_expr(tokens: &Vec<&str>, i: &mut usize) -> Result<Expr, String> {
    match tokens[*i] {
        "not" => {
            *i += 1;
            let atom = parse_atom(tokens, i)?;
            Ok(Expr::Not(Box::new(atom)))
        }
        "if" => {
            *i += 1;
            let body = parse_body(tokens, i)?;
            // expect "Then"
            if tokens[*i] != "then" {
                return Err(format!("expected Then, got {}", tokens[*i]));
            }
            *i += 1;
            let conclusion = parse_atom(tokens, i)?;
            Ok(Expr::Implies(Box::new(body), Box::new(conclusion)))
        }
        _ => parse_atom(tokens, i),
    }
}

fn parse_body(tokens: &Vec<&str>, i: &mut usize) -> Result<Expr, String> {
    // parse first element which could be Not <atom> or just <atom>
    let left = if tokens[*i] == "not" {
        *i += 1;
        let atom = parse_atom(tokens, i)?;
        Expr::Not(Box::new(atom))
    } else {
        parse_atom(tokens, i)?
    };

    // check if next token is And
    if *i < tokens.len() && tokens[*i] == "and" {
        *i += 1;
        let right = parse_body(tokens, i)?;
        Ok(Expr::And(Box::new(left), Box::new(right)))
    } else {
        Ok(left)
    }
}

fn parse_atom(tokens: &Vec<&str>, i: &mut usize) -> Result<Expr, String> {
    if *i >= tokens.len() {
        return Err(String::from("expected atom but reached end of input"));
    }
    let atom = Expr::Atom(String::from(tokens[*i]));
    *i += 1;
    Ok(atom)
}
