const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const { spawnSync } = require("node:child_process");
const [ticket, source, fixture] = process.argv.slice(2);
const rows = JSON.parse(fs.readFileSync(fixture, "utf8")).cases;
const implementation = fs.readFileSync(source, "utf8").split("#[cfg(test)]")[0];
const cases = rows.map(row => {
  const state = "OriginalJobOutputState::" + row.state[0].toUpperCase() + row.state.slice(1);
  const pages = row.pages.map(page => {
    const bytes = page.bytes == null ? "None" : "Some(&[" + page.bytes.join(",") + "])";
    return "output.page(" + page.offset + ", " + bytes + ", " + Boolean(page.closed) + ")?;";
  }).join("\n");
  const ack = row.ack == null ? "" : "output.acknowledge(" + row.ack + ")?;";
  return `{
    let mut output = QueryOutput::default();
    let result = (|| {
      output.offer(${state}, ${row.length})?;
      ${pages}
      assert!(output.take().is_none());
      ${ack}
      Ok::<(), &'static str>(())
    })();
    let verdict = match result {
      Err(_) => "refused",
      Ok(()) => match output.phase() {
        QueryOutputPhase::Step => "continue",
        QueryOutputPhase::Ready { .. } => "ready",
        _ => "pending",
      },
    };
    assert_eq!(verdict, ${JSON.stringify(row.expect)}, ${JSON.stringify(row.id)});
    if verdict == "ready" {
      assert_eq!(output.take(), Some([1, 2, 3].as_slice()));
      assert!(output.take().is_none());
    }
  }`;
});
const generated = path.join(ticket, "🗑️generated");
const rust = path.join(generated, "query-output-source.rs");
const binary = path.join(generated, process.platform === "win32" ? "query-output-source.exe" : "query-output-source");
const toolchainRoot = path.join(os.homedir(), ".rustup", "toolchains");
const pinned = fs.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1];
const executable = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = fs.readdirSync(toolchainRoot).find(name => name.startsWith(pinned) && fs.existsSync(path.join(toolchainRoot, name, "bin", executable)));
if (!installed) throw new Error("Pinned rustc unavailable");
fs.mkdirSync(generated, { recursive: true });
fs.writeFileSync(rust, `
extern crate self as semio_framework_actor;
#[derive(Clone, Copy)]
pub enum OriginalJobOutputState { Running, Done, Failed }
mod query_output {
${implementation.replace(/^\/\/!.*\n/m, "")}
}
use query_output::*;
fn main() {
  ${cases.join("\n")}
  let mut output = QueryOutput::default();
  output.offer(OriginalJobOutputState::Done, 1).unwrap();
  output.page(0, Some(&[13]), false).unwrap();
  output.page(1, None, true).unwrap();
  output.acknowledge(true).unwrap();
  output.discard();
  assert!(output.take().is_none());
  println!("Actual Rust query output validated ${cases.length} portable cases and cancelled publication.");
}
`);
const compile = spawnSync(path.join(toolchainRoot, installed, "bin", executable), ["--edition=2024", "-O", rust, "-o", binary], { stdio: "inherit" });
if (compile.status !== 0) process.exit(1);
process.exit(spawnSync(binary, [], { stdio: "inherit" }).status ?? 1);
