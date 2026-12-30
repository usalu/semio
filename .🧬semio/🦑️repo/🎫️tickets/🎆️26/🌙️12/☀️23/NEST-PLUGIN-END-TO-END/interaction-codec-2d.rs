//! 🔑️ Draft interaction identities; persisted instance keys remain unchanged.
#[derive(Debug, PartialEq)]
enum Target<'a> { Copy(&'a str, u32), Part(&'a str), Stock(&'a str), LinearCopy(&'a str, u32), LinearVertex(usize), LinearTarget }
fn integer<T: std::str::FromStr + std::fmt::Display>(text: &str) -> Option<T> { let value: T = text.parse().ok()?; (value.to_string() == text).then_some(value) }
fn pair(text: &str) -> Option<(&str, u32)> { let (id, copy) = text.rsplit_once('#')?; if id.is_empty() { return None } Some((id, integer(copy)?)) }
fn parse(key: &str) -> Option<Target<'_>> {
    if key == "linear:target" { return Some(Target::LinearTarget); }
    if let Some(value) = key.strip_prefix("linear:vertex:") { return Some(Target::LinearVertex(integer(value)?)); }
    if let Some(value) = key.strip_prefix("linear:copy:") { let (id, copy) = pair(value)?; return Some(Target::LinearCopy(id, copy)); }
    if let Some(value) = key.strip_prefix("copy:") { let (id, copy) = pair(value)?; return Some(Target::Copy(id, copy)); }
    if let Some(value) = key.strip_prefix("part:") { return (!value.is_empty()).then_some(Target::Part(value)); }
    if let Some(value) = key.strip_prefix("stock:") { return (!value.is_empty()).then_some(Target::Stock(value)); }
    None
}
fn main() { let args: Vec<_> = std::env::args().skip(1).collect(); let key = &args[0]; match parse(key) { Some(Target::Copy(id,n)) => println!("copy|{id}|{n}"), Some(Target::Part(id)) => println!("part|{id}"), Some(Target::Stock(id)) => println!("stock|{id}"), Some(Target::LinearCopy(id,n)) => println!("linear-copy|{id}|{n}"), Some(Target::LinearVertex(n)) => println!("linear-vertex|{n}"), Some(Target::LinearTarget) => println!("linear-target"), None => println!("invalid") } }
