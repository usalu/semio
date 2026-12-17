import {resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {prefix} from "./check-rotary-hammer-editor.mjs";
const overlay=new Map([...prefix].map(([p,a])=>[resolve(p),new TextEncoder().encode(a)]));
const base="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/",inf=base+"🧬️schema/💡️inferences/🧪️tests/🧫️cases/";
for(const n of ["wood-nail-gun-contact.json","rotary-hammer-anchor-hole.json"])overlay.set(resolve(inf+n),new Uint8Array(await Bun.file(import.meta.dir+"/"+n).arrayBuffer()));
const targets=[["editor",base+"✏️editor/🦀️.rs",base+"✏️editor/📦️packages/🦀️rust"],["modes",base+"✏️editor/🎭️modes/✏️edit/🦀️.rs",base+"✏️editor/🎭️modes/✏️edit/📦️packages/🦀️rust"],["workshop-test",base+"✏️editor/📌️panels/🛠️workshop/🧪️tests/🔬️unit/🦀️.rs",base+"✏️editor/📦️packages/🦀️rust"]];
const cfg=['target_arch="aarch64"','target_os="macos"','target_family="unix"','target_env=""','target_pointer_width="64"','target_endian="little"','panic="unwind"','test'], rows=[];
const read=async p=>{let f=Bun.file(p);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null};
for(const [name,path,manifest] of targets){const roster=await readRustSourceClosureV1([resolve(path)],process.cwd(),cfg,async p=>overlay.get(resolve(p))??read(p),{manifestDirectory:resolve(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);const counts=rustSourceCountsV1(roster);rows.push({name,...counts});console.log(JSON.stringify({name,...counts}));}
await Bun.write(import.meta.dir+"/rotary-hammer-editor-closure.md","# Rotary Hammer Editor Closure\n\nRead-only source closure over live source plus staged Nail and Rotary editor overlays; syntax only, no type or native run.\n\n```json\n"+JSON.stringify(rows,null,2)+"\n```\n");
