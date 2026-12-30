/** 🧾️ Names the sealed snapshot a published module was built from: the one whose files match every row of the module's source list,
 * whose tree digest the component receipt carries. <bun> <this file> <module folder> <snapshots folder> */
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [module, snapshots] = process.argv.slice(2).map((path) => resolve(path));
const receipt = JSON.parse(readFileSync(join(module!, "🧾️receipt.json"), "utf8")), sources = JSON.parse(readFileSync(join(module!, "🧾️sources.json"), "utf8"));
if (receipt.sourceTreeDigest !== sources.sourceTreeDigest) throw new Error("The source list does not belong to this receipt");
const rows: [string, string | null][] = sources.rows;
const unlike = (root: string): number => {
  let count = 0;
  for (const [path, sha] of rows) {
    const file = join(root, path), present = existsSync(file);
    if (sha === null ? present : !present || createHash("sha256").update(readFileSync(file)).digest("hex") !== sha) if (++count > 20) break;
  }
  return count;
};
const scored = readdirSync(snapshots!).filter((name) => /^[0-9a-f]{12}$/u.test(name)).map((name) => ({ name, unlike: unlike(join(snapshots!, name)) }));
const exact = scored.filter((row) => row.unlike === 0).map((row) => row.name);
if (!exact.length) {
  console.error(`No snapshot holds the ${rows.length} sources of this module: ${scored.map((row) => `${row.name} differs in ${row.unlike > 20 ? "over 20" : row.unlike}`).join(", ")}`);
  process.exit(1);
}
console.log(join(snapshots!, exact[0]!));
