const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const [harnessPath, shortcutPath, resolverPath, fixturePath] = process.argv.slice(2);
const harness = fs.readFileSync(harnessPath, "utf8");
for (const [file, name] of [[shortcutPath, "utility_keybinding_window"], [resolverPath, "resolve_window_utilities"]]) {
  const definition = fs.readFileSync(file, "utf8").match(new RegExp("(?:pub )?fn " + name + "[\\s\\S]*?\\n}"))?.[0];
  assert.ok(definition && harness.includes(definition), "harness differs from production " + name);
}
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
const s = JSON.stringify;
const ids = values => "vec![" + values.map(value => s(value) + ".into()").join(",") + "]";
const app = "AppDefinition { utilities: vec![" + fixture.app.utilities.map(id =>
  "UtilityDefinition { id: " + s(id) + ".into() }").join(",") + "], window_kinds: vec![" +
  fixture.app.windowKinds.map(kind => "WindowKindDefinition { id:" + s(kind.id) + ".into(), utilities:" + ids(kind.utilities) + "}").join(",") + "]}";
const cases = fixture.cases.map((row, i) => [
  "#[test] fn roster_" + i + "() {",
  "let app = " + app + ";",
  "let id = " + s(row.windowKindId) + ";",
  "let kind = app.window_kinds.iter().find(|row| row.id == id).unwrap();",
  "let expected: &[&str] = &[" + row.expected.map(s).join(",") + "];",
  "let actual = resolve_window_utilities(&app, kind);",
  "assert_eq!(actual.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(), expected);",
  "let mounted = [WindowScopeInstanceV1 { id: \"live\".into(), window_kind_id: id.into() }];",
  "for utility in &app.utilities {",
  "assert_eq!(utility_keybinding_window(&app, &mounted, Some(\"live\"), Some(&utility.id)), expected.contains(&utility.id.as_str()).then_some(\"live\"));",
  "}",
  "}",
].join("\n")).join("\n");
const dir = path.join(__dirname, "🗑️generated");
const home = path.join(process.env.HOME, ".rustup", "toolchains");
const channel = fs.readFileSync("rust-toolchain.toml", "utf8").match(/channel = "([^"]+)"/)[1];
const exe = path.join(home, fs.readdirSync(home).find(name => name.startsWith(channel + "-")), "bin", "rustc");
const source = path.join(dir, "utility-roster-" + process.pid + ".rs");
const binary = path.join(dir, "utility-roster-" + process.pid + (process.platform === "win32" ? ".exe" : ""));
fs.mkdirSync(dir, { recursive: true });
try {
  fs.writeFileSync(source, harness.slice(0, harness.indexOf("fn main()")) + cases);
  const compiled = spawnSync(exe, ["--edition=2024", "--test", source, "-o", binary], { encoding: "utf8" });
  assert.equal(compiled.status, 0, compiled.stderr);
  const tested = spawnSync(binary, [], { encoding: "utf8" });
  assert.equal(tested.status, 0, tested.stdout + tested.stderr);
  process.stdout.write(tested.stdout);
} finally {
  fs.rmSync(source, { force: true });
  fs.rmSync(binary, { force: true });
}
