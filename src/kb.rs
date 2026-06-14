use crate::expr::Expr;
use std::collections::HashSet;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Derivable {
    True,
    False,
    Unknown,
}

impl fmt::Display for Derivable {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Derivable::True => write!(f, "true"),
            Derivable::False => write!(f, "false"),
            Derivable::Unknown => write!(f, "unknown"),
        }
    }
}

pub struct KB {
    facts: HashSet<Expr>,
}

impl KB {
    pub fn new() -> KB {
        KB {
            facts: HashSet::new(),
        }
    }

    pub fn insert(&mut self, expr: Expr) -> bool {
        let negation = Expr::Not(Box::new(expr.clone()));
        if self.derives(&negation) == Derivable::True {
            println!("contradiction: KB already entails the negation of this expression");
            return false;
        }
        self.facts.insert(expr);
        true
    }

    pub fn show(&self) {
        println!("{:#?}", self.facts);
    }

    pub fn derives(&self, e: &Expr) -> Derivable {
        let mut visited = HashSet::new();
        self.derives_inner(e, &mut visited)
    }

    fn derives_inner<'a>(&'a self, e: &'a Expr, visited: &mut HashSet<&'a Expr>) -> Derivable {
        if visited.contains(e) {
            return Derivable::Unknown;
        }
        visited.insert(e);

        match e {
            Expr::Atom(_) => {
                if self.facts.contains(e) {
                    return Derivable::True;
                }
                for fact in &self.facts {
                    if let Expr::Implies(lhs, rhs) = fact {
                        if rhs.as_ref() == e {
                            let mut v = visited.clone();
                            if self.derives_inner(lhs, &mut v) == Derivable::True {
                                return Derivable::True;
                            }
                        }
                    }
                }
                Derivable::Unknown
            }
            Expr::And(lhs, rhs) => {
                let mut v1 = visited.clone();
                let mut v2 = visited.clone();
                match (
                    self.derives_inner(lhs, &mut v1),
                    self.derives_inner(rhs, &mut v2),
                ) {
                    (Derivable::True, Derivable::True) => Derivable::True,
                    (Derivable::False, _) | (_, Derivable::False) => Derivable::False,
                    _ => Derivable::Unknown,
                }
            }
            Expr::Not(inner) => match self.derives_inner(inner, visited) {
                Derivable::True => Derivable::False,
                Derivable::False => Derivable::True,
                Derivable::Unknown => Derivable::Unknown,
            },
            Expr::Implies(lhs, rhs) => {
                let mut v1 = visited.clone();
                let mut v2 = visited.clone();
                match (
                    self.derives_inner(lhs, &mut v1),
                    self.derives_inner(rhs, &mut v2),
                ) {
                    (_, Derivable::True) => Derivable::True,
                    (Derivable::False, _) => Derivable::True,
                    (Derivable::True, Derivable::False) => Derivable::False,
                    _ => Derivable::Unknown,
                }
            }
        }
    }
}
