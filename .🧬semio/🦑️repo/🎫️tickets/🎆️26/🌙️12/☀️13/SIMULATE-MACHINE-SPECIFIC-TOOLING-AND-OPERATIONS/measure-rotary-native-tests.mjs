import {resolve,dirname} from "node:path";
const {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const {plannedEdits}=await import("./compose-rotary-hammer-full.mjs");const overlay=new Map(plannedEdits.map(([p,,a])=>[resolve(p),typeof a==="string"?new TextEncoder().encode(a):a]));
const base="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/",inf=base+"🧬️schema/💡️inferences/",workshop=base+"✏️editor/🧪️tests/🪚️workshop/";
const tests=[["machine-replay",inf+"📦️packages/🦀️rust/Cargo.toml",inf+"🧪️tests/🔬️machine-replay/🦀️.rs"],["workshop-laws",workshop+"📦️packages/🦀️rust/Cargo.toml",workshop+"🦀️.rs"]];
const cfg=['test','target_arch="aarch64"','target_os="macos"','target_family="unix"','target_vendor="apple"','target_pointer_width="64"','target_endian="little"','panic="unwind"'];
const read=async p=>{let key=resolve(p);if(overlay.has(key))return overlay.get(key);let f=Bun.file(p);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null};
for(let[name,manifest,file]of tests){let d=dirname(resolve(manifest));let inputs=await readRustSourceClosureV1([resolve(file)],process.cwd(),cfg,read,{manifestDirectory:d,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);console.log(JSON.stringify({name,...rustSourceCountsV1(inputs)}))}
