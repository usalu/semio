import {createHash} from "node:crypto";
import {lstatSync, readFileSync, readdirSync, statfsSync} from "node:fs";
import {homedir} from "node:os";
import {resolve} from "node:path";

const workspace = process.cwd();
const cut = "c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0";
const retained = process.argv.includes("--retained-c121");
const source = retained ? resolve(homedir(), ".lv/o/3f08/c", cut.slice(0, 12)) : workspace;
if (retained) {
  const record = JSON.parse(readFileSync(resolve(source, ".snapshot.json"), "utf8"));
  const rows = createHash("sha256").update(readFileSync(resolve(source, ".snapshot.rows"))).digest("hex");
  if (record.digest !== cut || rows !== cut) throw Error("Retained collector source identity changed");
}
const library = resolve(source, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const root = resolve(workspace, ".cache/b/r/m/u");
const {resolveDiskImageMarksV1} = await import(resolve(library, "🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts"));
const {removeIdleLaneV1} = await import(resolve(library, "⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts"));

const active = "qc2bbd7";
const idle = "q369692";
const lane = (id: string) => resolve(root, "l", id);
const read = (id: string, name: string) => JSON.parse(readFileSync(resolve(lane(id), name), "utf8"));
const holders = (id: string) => readdirSync(resolve(lane(id), "v")).length;
const volume = () => statfsSync(root);
const before = volume();
const marks = resolveDiskImageMarksV1({capacityBytes: before.blocks * before.bsize});
const freeBytes = before.bavail * before.bsize;
const now = Date.now();
const exactLanes = () => {
  const obsolete = lstatSync(lane(idle));
  const current = lstatSync(lane(active));
  return !obsolete.isSymbolicLink() && obsolete.dev === 16777259 && obsolete.ino === 2207773
    && !current.isSymbolicLink() && current.dev === obsolete.dev && current.ino === 2540922
    && read(idle, "product.json").key === "3696928aa48fd81b2e8b908eedc4d23f8bde3683f9ddf3839c3d5e62c4b265d3"
    && read(active, "product.json").key === "c2bbd7f46d435880fd254c50a7b866877fe0d331c03551b094a5c1bb4955c0f3"
    && Number(read(idle, "lane.json").holdUntilMs) < now && holders(idle) === 0 && holders(active) > 0;
};
const expected = exactLanes();
const eligible = expected && freeBytes < marks.softBytes;
const apply = process.argv.includes("--apply");
console.log(JSON.stringify({active, idle, expected, eligible, apply, retained, freeBytes, ...marks}));
if (apply && eligible) {
  const removed = removeIdleLaneV1(root, idle, now, (kind, detail) => console.log(JSON.stringify({kind, detail})),
    undefined, () => {
      const current = volume();
      return exactLanes() && current.bavail * current.bsize < marks.softBytes;
    });
  const after = volume();
  console.log(JSON.stringify({removed, freeAfterBytes: after.bavail * after.bsize}));
  if (!removed) process.exitCode = 1;
}
