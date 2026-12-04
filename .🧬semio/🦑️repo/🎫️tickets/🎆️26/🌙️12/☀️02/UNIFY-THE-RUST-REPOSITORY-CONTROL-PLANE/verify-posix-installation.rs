#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs"]
mod installation;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match installation::publish_invocation(&args) {
        Some(Ok(())) => {}
        Some(Err(error)) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
        None => std::process::exit(2),
    }
}
