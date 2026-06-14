#[derive(Hash, Eq, PartialEq, Debug, Clone)]
pub enum Expr {
    Atom(String),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Implies(Box<Expr>, Box<Expr>),
}
