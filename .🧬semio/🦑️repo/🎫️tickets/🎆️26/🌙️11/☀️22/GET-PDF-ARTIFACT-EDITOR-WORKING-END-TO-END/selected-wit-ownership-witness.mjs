import fs from "node:fs";
import { spawnSync } from "node:child_process";

const root = new URL(".", import.meta.url);
const staged = fs.readFileSync(new URL("🗑️generated/selected-wit-composed.rs", root), "utf8");
const first = staged.indexOf("struct PreparedWitTurn(");
const last = staged.indexOf("fn kernel_turn_result_to_wit(", first);
if (first < 0 || last < first) throw Error("missing prepared bridge implementation");
const implementation = staged.slice(first, last);
const fixtures = JSON.parse(fs.readFileSync(new URL("selected-wit-move-cases.json", root), "utf8"));
const literal = value => '"' + value.replaceAll("\\", "\\\\").replaceAll('"', '\\"') + '"';
const rows = fixtures.map(({rows,valid}) => {
  const values = rows.map(row => {
    if (row.marker !== undefined) return "TestRow::Other(" + row.marker + ")";
    const bytes = Buffer.from(row.revision, "hex");
    const lanes = [0, 8, 16, 24].map(offset => bytes.readBigUInt64BE(offset) + "u64");
    return "TestRow::Selected(" + [row.port,row.parent,row.id].map(literal).join(",")
      + ",[" + [...bytes].join(",") + "],[" + lanes.join(",") + "])";
  });
  return "(&[" + values.join(",") + "]," + valid + ")";
});
const path = new URL("🗑️generated/selected-wit-ownership-witness", root);
const template = fs.readFileSync(new URL("selected-wit-ownership-witness.rs", root), "utf8");
const compiled = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", decodeURIComponent(path.pathname), "-"], {
  input: template.replace("/*IMPLEMENTATION*/", implementation).replace("/*FIXTURES*/", rows.join(",\n")),
  encoding:"utf8",
});
if (compiled.status !== 0) throw Error(compiled.stderr || compiled.error);
const checked = spawnSync(decodeURIComponent(path.pathname), [], {encoding:"utf8"});
if (checked.status !== 0) throw Error(checked.stderr || checked.error);
console.log(checked.stdout.trim());
