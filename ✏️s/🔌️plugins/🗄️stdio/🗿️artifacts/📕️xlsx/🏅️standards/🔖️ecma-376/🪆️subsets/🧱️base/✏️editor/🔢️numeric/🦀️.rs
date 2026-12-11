//! 🔢 Dependency-free incremental numeric formula grammar.
#[path = "numeric-lexer.rs"]
pub mod lexer;
#[path = "numeric-parser.rs"]
pub mod parser;

#[path = "range-expression.rs"]
pub mod range_expression;

#[cfg(test)]
#[path = "🧪️tests/🔬️range/🦀️.rs"]
mod range_expression_laws;
