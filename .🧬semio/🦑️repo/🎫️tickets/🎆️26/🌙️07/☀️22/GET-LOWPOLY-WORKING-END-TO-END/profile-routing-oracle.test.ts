import { test, expect } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { Command, Option } from "commander";
const workspace = process.cwd();
const corpus = JSON.parse(readFileSync(resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🧪️tests/🔣️.json"), "utf8"));
const generated = resolve(import.meta.dir, "🗑️generated"), binary = resolve(generated, "profile-routing-harness" + (process.platform === "win32" ? ".exe" : ""));
const source = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🦀️.rs");
const harness = `extern crate self as semio_framework_repo_command_code_style;\nuse std::path::Path;\npub struct Text { pub en: String, pub de: String }\nimpl Text { pub fn render(&self, _: Option<&str>) -> String { self.en.clone() } }\npub trait Runner { fn run(&self, tool: &str, arguments: &[String], root: &Path, cancelled: &dyn Fn() -> bool) -> Result<i32, Text>; }\npub struct RegistryRunner;\n#[path = ${JSON.stringify(source)}] mod actual;\nfn main() { let args: Vec<String> = std::env::args().skip(1).collect(); let plan = actual::plan(actual::Command::Components, &args).unwrap_or_else(|_| std::process::exit(2)); for word in plan.call.arguments { println!("{word}"); } }\n`;
test("native planner agrees with neutral cases and Commander", () => {
  mkdirSync(generated, { recursive: true });
  const harnessFile = resolve(generated, "profile-routing-harness.rs");
  writeFileSync(harnessFile, harness);
  const compiled = spawnSync("repo", ["tools", "exec", "--light", "rustc", "--", "--edition=2021", "-Awarnings", harnessFile, "-o", binary], { encoding: "utf8" });
  expect(compiled.status).toBe(0);
  for (const row of corpus.profileRouting.cases) {
    const result = spawnSync(binary, row.args, { encoding: "utf8" });
    expect(result.status).toBe(0);
    const args = result.stdout.trimEnd().split("\n"), boundary = args.indexOf("--");
    expect(args.slice(boundary + 1)).toEqual(row.args);
    const flags = args.slice(0, boundary).filter((word: string) => word.startsWith("--configuration="));
    expect(flags).toEqual(row.configuration ? ["--configuration=" + row.configuration] : []);
    const parser = new Command().exitOverride().configureOutput({ writeErr: () => {} });
    parser.command("describe").argument("<plugin>").addOption(new Option("--profile <mode>").choices(["prototype", "release"])).option("--facet <facet>");
    parser.command("iterate").argument("<plugin>");
    parser.command("profile-independence").option("--sample <count>");
    parser.parse(row.args, { from: "user" });
    expect(parser.commands.find(command => command.name() === row.args[0])?.opts().profile ?? null).toBe(row.configuration);
  }
});
