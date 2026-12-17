import {resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const stud=Bun.argv.includes("--with-stud");
const {plannedEdits}=await import(stud?"./compose-stud-welder-archive.mjs":"./compose-floor-saw-joint-full.mjs");

const base="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const sources=new Map(plannedEdits.map(([path,,after])=>[path,after]));
if(Bun.argv.includes("--with-owners")) {
    for(const [key,script] of [["process3dAppManifestPrefix","app-manifest"],["process3dWorkcellRecipePrefix","workcell-recipe"],["process3dSqliteCatalogPrefix","sqlite-catalog"],["process3dSqliteSemanticPrefix","sqlite-semantic"],["process3dToolMetricsPrefix","tool-metrics"]]) {
        globalThis[key]=sources;
        const {plannedEdits}=await import("./stage-process3d-"+script+"-owner.mjs");
        for(const [path,,after] of plannedEdits) sources.set(path,after);
    }
}
const overlay=new Map([...sources].map(([path,after])=>[resolve(path),new TextEncoder().encode(after)]));
const targets=[
    ["editor",base+"/✏️editor","🦀️.rs"],
    ["modes",base+"/✏️editor/🎭️modes/✏️edit","🦀️.rs"],
    ["panels",base+"/✏️editor/📌️panels","🦀️.rs"],
    ["workshop-test",base+"/✏️editor","📌️panels/🛠️workshop/🧪️tests/🔬️unit/🦀️.rs"],
    ["inference",base+"/🧬️schema/💡️inferences","🦀️.rs"],
    ["native-machining",base+"/🧬️schema/💡️inferences","🧪️tests/🔬️machine-replay/🪚️machining/🦀️.rs"],
    ["machine-planning",base+"/🧬️schema/💡️inferences/🛠️machine-planning","🦀️.rs"],
    ["manifest-owner",base+"/✏️editor/📜️manifest","🦀️.rs"],
    ["model",base+"/🧬️schema","🦀️.rs"],
];
const cfg=['target_arch="aarch64"','target_os="macos"','target_family="unix"','target_env=""','target_pointer_width="64"','target_endian="little"','panic="unwind"','test'];
const read=async p=>{const f=Bun.file(p);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null;};
const rows=[];
for(const [name,folder,path] of targets) {
    if(!overlay.has(resolve(folder,path))&&!await Bun.file(resolve(folder,path)).exists()) continue;
    const manifestDirectory=resolve(folder,"📦️packages/🦀️rust");
    const roster=await readRustSourceClosureV1([resolve(folder,path)],process.cwd(),cfg,async p=>overlay.get(resolve(p))??read(p),{manifestDirectory,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
    const counts=rustSourceCountsV1(roster);
    rows.push({name,files:counts.files,bytes:counts.bytes,lines:counts.lines,embedded:counts.embedded});
}
console.log(rows);
await Bun.write(import.meta.dir+(stud?"/stud-welder-split-owner-closure.md":Bun.argv.includes("--with-owners")?"/floor-saw-joint-split-owner-closure.md":"/full-floor-saw-joint-closure.md"),(stud?"# Stud Welder Source Closure":"# Floor Saw Control Joint Source Closure")+"\n\nNative test source closure over the prospective predecessors and floor-saw editor. Counts describe source admission budgets and do not establish native or browser behavior.\n\n| Target | Files | Source bytes | Source lines | Embedded bytes |\n| --- | ---: | ---: | ---: | ---: |\n"+rows.map(x=>"| "+[x.name,x.files,x.bytes,x.lines,x.embedded.bytes].join(" | ")+" |").join("\n")+"\n");
