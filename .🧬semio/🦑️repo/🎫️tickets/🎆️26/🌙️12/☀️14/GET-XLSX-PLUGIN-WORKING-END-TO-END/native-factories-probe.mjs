import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = join(ticket, ...Array(7).fill(".."));
const owner = join(root, "✏️s", "🔌️plugins", "🗄️stdio", "📇️registry", "🧬️contract", "✏️editing", "🦀️.rs");
const live = readFileSync(owner, "utf8");
const start = live.lastIndexOf("#[macro_export]", live.indexOf("macro_rules! snapshot_details_editor_support"));
const end = live.indexOf("#[cfg(test)]", start);
if (start < 0 || end <= start) throw Error("The editor support macro must exist");
const fixture = JSON.parse(readFileSync(join(ticket, "native-factory-routes.json"), "utf8"));

const rows = fixture.cases.map(({ id, factories, bounded, tool, expected }) => {
    const owner = factories.length === 0 ? "Zero" : factories.length === 1 ? "One" : "Two";
    const route = tool;
    if (bounded.length > 0 && route !== "bounded") throw Error("Fixture uses an undeclared bounded action");
    return `assert_eq!(route::<${owner}>(${JSON.stringify(route)}), ${expected === null ? "None" : `Some(${JSON.stringify(expected)})`}, ${JSON.stringify(id)});`;
});
const runner = `#[test]\nfn neutral_fixture() {\n${rows.join("\n")}\n}\n`;
const rustc = spawnSync("rustup", ["which", "--toolchain", "nightly-2026-07-20", "rustc"], { cwd: root, encoding: "utf8" });
if (rustc.status !== 0) throw Error(rustc.stderr || rustc.error?.message);
const target = join(ticket, "🗑️generated", "native-factories-probe" + (process.platform === "win32" ? ".exe" : ""));
const unit = readFileSync(join(ticket, "native-factories-probe.rs"), "utf8");
const compile = spawnSync(rustc.stdout.trim(), ["--edition=2024", "--crate-name", "native_factories_probe", "--test", "-", "-o", target], {
    cwd: root, input: live.slice(start, end) + unit + runner, stdio: ["pipe", "inherit", "inherit"],
});
if (compile.status !== 0) process.exit(compile.status ?? 1);
const result = spawnSync(target, [], { stdio: "inherit" });
process.exitCode = result.status ?? 1;
