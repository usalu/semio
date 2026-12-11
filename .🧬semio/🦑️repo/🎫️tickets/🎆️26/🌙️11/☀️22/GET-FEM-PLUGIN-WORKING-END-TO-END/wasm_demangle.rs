use std::io::{BufRead, Write};
fn main() {
    let (i, o) = (std::io::stdin(), std::io::stdout());
    let mut o = std::io::BufWriter::new(o.lock());
    for l in i.lock().lines() {
        let l = l.unwrap();
        writeln!(o, "{:#}", rustc_demangle::demangle(&l)).unwrap();
    }
}
