"""🔖️ Moves the launcher version from the Go constant into `🔖️current/🔣️.json`. Run in the wave that deletes the Go launcher. Without a target nothing is written: `--check` (the default), `--apply` for the live tree, `--overlay DIR` for copies.

Usage / Aufruf: python3 -B version.py [--check | --apply | --overlay DIR]"""
import re
from pathlib import Path

from patch import arguments

HERE = Path(__file__).resolve().parent
REPOSITORY = next(p for p in HERE.parents if (p / "🧰️framework").is_dir())
MODULES = REPOSITORY / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
ARGS = arguments()
changed = {}


def edit(name, pattern, new, flags=re.S | re.M):
    path = MODULES / name
    text = changed.get(path) or path.read_text(encoding="utf-8")
    text, hits = re.subn(pattern, lambda match: new, text, count=1, flags=flags)
    if hits != 1:
        raise SystemExit(f"{name}: {pattern!r} not found")
    changed[path] = text


current = "🚀️launcher/🔖️current/🔣️.json"
declared = re.search(r'^const Version = "([^"]+)"$', (MODULES / "🚀️launcher/📦️packages/🐹️go/🏛️core/🐹️.go").read_text(encoding="utf-8"), re.M)[1]
edit(current, r'^  "versionSource": "[^"]*",\n', f'  "launcherVersion": "{declared}",\n')

script = "🚀️launcher/🔖️current/🟦️.ts"
edit(script, r"/\*\* 🏷️ The version the Go launcher.*?(?=/\*\* 📖️ Reads)", "")
edit(script, r"/\*\* 📖️ Reads the declared launcher version.*?\n}\n", '''/** 📖️ Reads the declared launcher version of the checkout at `root`, refusing a checkout that declares none. */
export function checkoutLauncherVersionV1(root: string): string {
  const source = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🔖️current/🔣️.json";
  const version: unknown = JSON.parse(readFileSync(join(root, source), "utf8")).launcherVersion;
  if (typeof version !== "string" || !/^\\d+\\.\\d+\\.\\d+$/u.test(version)) throw new Error(`No launcher version declared in ${source}`);
  return version;
}
''')

rust = "⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs"
edit(rust, r'^const VERSION: &str = "[^"]*";\n', '''fn launcher_version() -> &'static str {
    static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    VERSION.get_or_init(|| serde_json::from_str::<Value>(include_str!("../../../🚀️launcher/🔖️current/🔣️.json")).ok().and_then(|policy| policy["launcherVersion"].as_str().map(str::to_string)).expect("🔖️current declares the launcher version"))
}
''')
edit(rust, r"fn launcher_line\(language: &str\) -> String \{\n    match", "fn launcher_line(language: &str) -> String {\n    let version = launcher_version();\n    match")
edit(rust, r"repo Launcher \{VERSION\}", "repo Launcher {version}")
edit(rust, r"repo launcher \{VERSION\}", "repo launcher {version}")

test = "🚀️launcher/🧪️tests/🔖️current-launcher/🟦️.ts"
edit(test, r'const goCore = readFileSync.*?(?=test\("the verdict follows)', '''test("the launcher the checkout declares satisfies the minimum it requires", () => {
  expect(compareLauncherVersionsV1(policy.launcherVersion, policy.minimumLauncher)).toBeGreaterThanOrEqual(0);
});

''')
edit(test, r"declaredLauncherVersionV1, ", "")
if "readFileSync(" not in changed[MODULES / test]:
    edit(test, r'^import \{readFileSync\} from "node:fs";\n', "")

install = "🚀️launcher/📥️install/🧪️tests/🟦️.ts"
edit(install, r'test\("the seed reports the version the Go launcher declares".*?\n}\);\n\n', "")
edit(install, r"declaredLauncherVersionV1,", "")
edit("🚀️launcher/📥️install/🧪️tests/🔣️.json", r',\n\s*"go": "package launcher[^\n]*"', "")

TARGET = REPOSITORY if ARGS.apply else ARGS.overlay
print(("changed " if TARGET else "would change ") + f"{len(changed)} files")
for path, text in changed.items():
    print(f"  {path.relative_to(REPOSITORY)}")
    if TARGET:
        target = TARGET / path.relative_to(REPOSITORY)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
