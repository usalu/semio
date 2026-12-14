import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [candidate, expectedInventory] = Bun.argv.slice(2);
if (!candidate || !/^[a-z][a-z0-9-]*$/.test(candidate) || !/^[a-f0-9]{64}$/.test(expectedInventory ?? "")) throw Error("Expected candidate and inventory SHA-256");
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, candidate);
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const inventory = readFileSync(join(source, "inventory.json"));
if (digest(inventory) !== expectedInventory) throw Error("Candidate inventory changed");
const paths = JSON.parse(inventory.toString("utf8")) as [string, string | null, string, string][];
function pinned(path: string) {
  const postimage = paths.find(row => row[0] === path)?.[2];
  const bytes = readFileSync(join(source, "tree", path));
  if (digest(bytes) !== postimage) throw Error("Candidate postimage changed: " + path);
  return bytes.toString("utf8");
}

const values = pinned("✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/🔢️values/🦀️.rs");
const boundary = pinned("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/⚖️boundary/🦀️.rs");
const standardValues = values.replace(/^[ \t]*#\[(?:canonical_json|value)\([^\r\n]*\)\]\r?\n/gm, "")
  .replace(/,\s*(?:value_derive::ToValue|semio_framework_value::(?:NativeReceive|CanonicalJsonTree|RetireOwned|RetainedClone))\b/g, "");
if (/(?:semio_framework_|value_derive::)/.test(standardValues)) throw Error("Unexpected framework dependency in Part21 values");
const tests = [
  "inline_path_reborrows_nested_values_without_pointers",
  "inline_byte_cursor_reborrows_and_stays_terminal",
  "inline_id_search_uses_one_ordered_probe_per_turn",
].map(name => {
  const start = "    #[test]\n    fn " + name + "() {";
  const index = boundary.indexOf(start);
  const end = boundary.indexOf("\n    }", index);
  if (index < 0 || end < index || index !== boundary.lastIndexOf(start)) throw Error("Missing exact boundary regression: " + name);
  return boundary.slice(index, end + "\n    }".length);
});
const prefix = "#![allow(dead_code)]\nuse std::fmt::{self, Write};\nmod values {\n";
const isolatedFixture = `
#[cfg(test)]
mod selected_boundary_tests {
    use super::values::*;

    struct FixtureDocument { instances: Vec<Part21Instance> }
    fn document(ids: &[u64], _: usize) -> FixtureDocument {
        FixtureDocument {
            instances: ids.iter().map(|&id| Part21Instance { id, entities: Vec::new() }).collect(),
        }
    }

`;
const workspace = join(generated, "part21-values-standalone");
mkdirSync(workspace, { recursive: true });
const out = join(workspace, candidate + ".rs");
writeFileSync(out, prefix + standardValues + "\n}\n" + isolatedFixture + tests.join("\n\n") + "\n}\n");
console.log(out);
