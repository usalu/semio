import {resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const {plannedEdits}=await import("./compose-tenoner-dowel-replay-owner.mjs");let overlay=new Map(plannedEdits.map(([p,,a])=>[p,a]));
const project="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/", inf=project+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/",machine=inf+"🛠️machine-planning/", cut=project+"🔨️modules/🪚️cut-planning/",brep="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/";
const replay=project+"🔨️modules/🌳️replay-core/";
const units=[["replay-core",replay+"🦀️.rs",replay+"📦️packages/🦀️rust"],["cut-planning",cut+"🦀️.rs",cut+"📦️packages/🦀️rust"],["machine-planning",machine+"🦀️.rs",machine+"📦️packages/🦀️rust"],["inferences",inf+"🦀️.rs",inf+"📦️packages/🦀️rust"],["engine",brep+"🦀️.rs",brep+"📦️packages/🦀️rust"]];
const cfg=['target_arch="aarch64"','target_os="macos"','target_family="unix"','target_env=""','target_pointer_width="64"','target_endian="little"','panic="unwind"','test'];
const read=async p=>{let key=[...overlay.keys()].find(k=>resolve(k)===resolve(p));if(key)return new TextEncoder().encode(overlay.get(key));let f=Bun.file(p);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null};
let rows=[];for(const [name,path,manifest] of units){let roster=await readRustSourceClosureV1([resolve(path)],process.cwd(),cfg,read,{manifestDirectory:resolve(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);rows.push({name,...rustSourceCountsV1(roster)});}
console.log(JSON.stringify(rows,null,2));await Bun.write(import.meta.dir+"/wood-tenoner-dowel-replay-carve-test-closure.md","# Tenoner staged source closure\n\n"+JSON.stringify(rows,null,2)+"\n");
