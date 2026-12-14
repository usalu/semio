import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [candidate, expectedInventory] = Bun.argv.slice(2);
if (!candidate || !/^[a-z][a-z0-9-]*$/.test(candidate) || !/^[a-f0-9]{64}$/.test(expectedInventory ?? "")) throw Error("Expected candidate and inventory SHA-256");
const generated = join(import.meta.dir, "🗑️generated");
const stage = join(generated, candidate);
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const inventory = readFileSync(join(stage, "inventory.json"));
if (digest(inventory) !== expectedInventory) throw Error("Candidate inventory changed");
const writerPath = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧰️writer/🦀️.rs";
const expected = (JSON.parse(inventory.toString("utf8")) as [string, string | null, string, string][]).find(row => row[0] === writerPath)?.[2];
const bytes = readFileSync(join(stage, "tree", writerPath));
if (digest(bytes) !== expected) throw Error("IFC writer stage changed");
const writer = bytes.toString("utf8");
const opening = "//#region 🔖️GlobalId";
const start = writer.indexOf(opening);
const end = writer.indexOf("//#endregion 🔖️GlobalId", start);
if (start < 0 || end <= start || writer.lastIndexOf(opening) !== start) throw Error("The IFC GUID region changed");
const source = writer.slice(start, end);
const vectors: {rows: {key: string, guid: string}[]} = JSON.parse(readFileSync(join(import.meta.dir, "ifc-house-identity-vectors.json"), "utf8"));
const fixtures = vectors.rows.map(({key, guid}) => `        (${JSON.stringify(key)}, ${JSON.stringify(guid)}),`);
const dir = join(generated, "part21-values-standalone");
mkdirSync(dir, { recursive: true });
const out = join(dir, candidate + "-ifc-guids.rs");
writeFileSync(out, `${source}
#[test]
fn house_library_and_selected_roots_preserve_ifc_global_ids() {
    let fixtures = [
${fixtures.join("\n")}
    ];
    for (key, expected) in fixtures {
        let guid = global_id(key);
        assert_eq!(guid, expected);
        assert_eq!(guid.len(), 22);
        assert!(guid.bytes().next().is_some_and(|byte| (b'0'..=b'3').contains(&byte)));
    }
}
`);
console.log(out);
