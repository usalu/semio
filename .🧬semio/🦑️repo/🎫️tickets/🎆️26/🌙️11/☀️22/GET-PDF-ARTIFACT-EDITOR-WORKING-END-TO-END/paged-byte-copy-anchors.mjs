import fs from "node:fs";

const module = "🧰️framework/🔨️modules/🌱️value/📦️paged/🦀️.rs";
const original = "    pub fn to_vec_owner(&self) -> Vec<u8> {\n        self.iter().collect()\n    }";
const replacement = [
  "    pub fn to_vec_owner(&self) -> Vec<u8> {",
  "        let length = self.len();",
  "        let mut output = Vec::with_capacity(length);",
  "        while output.len() < length {",
  '            let page = self.contiguous_at(output.len()).expect("initialized byte page");',
  "            output.extend_from_slice(page);",
  "        }",
  "        output",
  "    }",
].join("\n");
const source = fs.readFileSync(module, "utf8");
if (source.split(original).length !== 2) throw Error("PagedBytes conversion anchor no longer matches");
if (process.argv.includes("--apply")) fs.writeFileSync(module, source.replace(original, replacement));
else fs.writeFileSync(new URL("🗑️generated/paged-byte-copy-stage.rs", import.meta.url), replacement + "\n");
