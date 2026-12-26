/** 🔏️ Proves the opted-in CAD link inputs against the managed source record. */
import { createHash } from "node:crypto";
import { readFileSync, realpathSync } from "node:fs";
import { isAbsolute, join } from "node:path";

const [root, digest] = process.argv.slice(2);
if (!root || !isAbsolute(root) || root !== realpathSync(root) || !digest || !/^sha256:[a-f0-9]{64}$/.test(digest)) {
  throw new Error("Provide a canonical managed source root and its full SHA-256 digest");
}

const receipt = JSON.parse(readFileSync(root + ".receipt.json", "utf8"));
const execution = JSON.parse(readFileSync(root + ".execution.json", "utf8"));
if (receipt.snapshotRoot !== root || receipt.digest !== digest || receipt.consistent !== true || execution.sources !== digest) {
  throw new Error("Managed source records do not match the requested CAD source");
}

const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const child = os + "/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group";
const files = [
  "Cargo.toml",
  "Cargo.lock",
  "rust-toolchain.toml",
  "🌎️hub/Cargo.toml",
  "🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts",
  os + "/🏪️store/⚙️engine/🧳️bundle/🦀️.rs",
  child + "/🦀️.rs",
  child + "/🧪️tests/🦀️.rs",
  child + "/🧪️tests/🔣️.json",
];
for (const file of files) {
  const path = join(root, file);
  if (realpathSync(path) !== path) throw new Error("Managed source input resolves outside its recorded path: " + file);
  const actual = createHash("sha256").update(readFileSync(path)).digest("hex");
  if (execution.files?.[file] !== actual) throw new Error("Managed source input digest mismatch: " + file);
  console.log(actual + "  " + file);
}
console.log("Managed CAD source " + digest);
