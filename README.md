# 🧠 Modus Ponens Engine

A propositional logic engine built in Rust. Define facts and inference rules in natural language, then query the knowledge base using backward chaining.

---

## What is Modus Ponens?

Modus Ponens is a fundamental rule of logic:

```
If P implies Q, and P is true, then Q is true.
```

This engine extends that into a full backward chaining system — given a query, it recursively searches the knowledge base for a chain of implications that proves it true.

**Example:**

```
>> rain -> wet
added to KB
>> wet -> slippery
added to KB
>> rain
added to KB
>> slippery?
true
```

The engine derives `slippery` by chaining: `rain → wet → slippery`.

---

## Features

- Natural language-style input for facts and rules
- Backward chaining inference engine
- Supports compound expressions: `And`, `Not`, `Implies`
- Cycle detection to prevent infinite loops
- Inspect the knowledge base at any time

---

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable)

### Run

```bash
git clone https://github.com/your-username/modus-ponens
cd modus-ponens
cargo run
```

---

## Usage

Once running, you get an interactive prompt:

```
Modus Ponens Started
>>
```

### Add a fact

```
>> rain
added to KB
```

### Add an implication rule

```
>> rain -> wet
added to KB
```

### Query the KB

```
>> slippery?
true
```

### Inspect the KB

```
>> show kb
```

---

## Expression Types

| Expression | Syntax example | Meaning |
|---|---|---|
| Atom | `rain` | A simple fact |
| Implies | `rain -> wet` | If rain then wet |
| And | `rain and wind` | Both must be true |
| Not | `not rain` | Negation |

---

## Architecture

```
src/
├── main.rs       # REPL loop and input handling
├── expr.rs       # Expr enum: Atom, Not, And, Implies
├── kb.rs         # Knowledge base + backward chaining
└── nlp.rs        # Natural language parser
```

### Inference — Backward Chaining

Given a query `e`, the engine:

1. If `e` is an `Atom` — check if it exists directly in the KB
2. If not found — search for any `Implies(lhs, e)` in the KB and recursively derive `lhs`
3. If `e` is `And(a, b)` — derive both `a` and `b`
4. If `e` is `Not(a)` — derive that `a` is false
5. A `visited` set prevents infinite loops on circular rules
