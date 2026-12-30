import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";

const fixture = fileURLToPath(new URL("./🧫️pages-portability.json", import.meta.url));
const verifier = fileURLToPath(new URL("./🐍️verify-pages-checkout.py", import.meta.url));
const cases = JSON.parse(readFileSync(fixture, "utf8"));
const validate = new Ajv().compile({
  type: "string",
  allOf: [
    { pattern: "^[^<>:\"/\\\\|?*\\x00-\\x1F]+$" },
    { not: { pattern: "[. ]$" } },
    { not: { pattern: "^(?:[Cc][Oo][Nn]|[Pp][Rr][Nn]|[Aa][Uu][Xx]|[Nn][Uu][Ll]|(?:[Cc][Oo][Mm]|[Ll][Pp][Tt])[1-9¹²³])(?:\\.|$)" } },
  ],
});
const base = "/test";
const portable = ({ paths }) => {
  const spellings = new Map();
  for (const path of paths) {
    if ((base + "/" + path).length > 256) return false;
    const parts = path.split("/");
    for (let index = 0; index < parts.length; index += 1) {
      if (!validate(parts[index])) return false;
      const prefix = parts.slice(0, index + 1).join("/");
      const key = prefix.normalize("NFC").toLowerCase();
      if (spellings.has(key) && spellings.get(key) !== prefix) return false;
      spellings.set(key, prefix);
    }
  }
  return true;
};
for (const sample of cases) assert.equal(portable(sample), sample.valid, sample.name);
const python = [
  "from pathlib import Path",
  "from runpy import run_path",
  "import json, sys",
  "check = run_path(sys.argv[1])['portable_path_length']",
  "rows = json.loads(Path(sys.argv[2]).read_text(encoding='utf-8'))",
  "root = Path(sys.argv[3])",
  "for row in rows:",
  " try:",
  "  longest = check(root, [root / Path(name) for name in row['paths']])",
  "  outcome = longest <= 256",
  " except ValueError:",
  "  outcome = False",
  " assert outcome == row['valid'], row['name']",
  "print(len(rows))",
].join("\n");
const result = spawnSync("repo", ["tools", "exec", "--light", "python", "--", "-c", python, verifier, fixture, base], { encoding: "utf8" });
assert.equal(result.status, 0, (result.error ?? result.stderr) + result.stdout);
assert.ok(result.stdout.split(/\r?\n/u).includes(String(cases.length)));
console.log(cases.length + " portability cases matched Python and the Ajv filename oracle.");
