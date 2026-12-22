import { readFile } from "node:fs/promises";
import { resolve,dirname } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve(".");
const base="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets";
const read=async(path:string)=>{try { return new Uint8Array(await readFile(path)); } catch(error) {if ((error as NodeJS.ErrnoException).code==="ENOENT")return null; throw error;}};
for (const subset of ["🧱️base", "🌉️transitional", "🔒️strict"]) {
 const directory=base+"/"+subset+"/📦️packages/🦀️rust";
 const owner={manifestDirectory:resolve(directory),generated:()=>{},compilerGenerated:()=>{}};
 const rows=await readRustSourceClosureV1([directory+"/🦀️.rs"],root,["target_arch=\"wasm32\"","target_os=\"unknown\"","target_family=\"wasm\""],read,owner);
 const counts=rustSourceCountsV1(rows); console.log(JSON.stringify({subset,counts}));
 if(counts.files>32 || counts.bytes>262144 || counts.lines>4000) throw Error(`source boundary exceeded: ${subset}`);
}

const ownerPolicyPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";
const limits = JSON.parse(await readFile(ownerPolicyPath, "utf8")).storage.sourceBoundary.unitLimits;
for (const name of ["calculation", "mutations", "vocabulary"]) {
    const unit = limits.find(({ packageName }: { packageName: string }) => packageName === "semio-s-artifact-stdio-xlsx-base-" + name);
    if (!unit) throw new Error("Missing XLSX source policy for " + name);
    const manifestDirectory = dirname(unit.manifest);
    const source = resolve(manifestDirectory, "../../🦀️.rs").slice(root.length + 1);
    const owner = { manifestDirectory: resolve(manifestDirectory), generated: () => {}, compilerGenerated: () => {} };
    const rows = await readRustSourceClosureV1([source], root, ["target_arch=\"wasm32\"", "target_os=\"unknown\"", "target_family=\"wasm\""], read, owner);
    const counts = rustSourceCountsV1(rows);
    if (counts.files > unit.maxSourceFiles || counts.bytes > unit.maxSourceBytes || counts.lines > unit.maxActiveLines) process.exitCode = 1;
    console.log(JSON.stringify({ unit: name, counts, limits: [unit.maxSourceFiles, unit.maxSourceBytes, unit.maxActiveLines] }));
}
