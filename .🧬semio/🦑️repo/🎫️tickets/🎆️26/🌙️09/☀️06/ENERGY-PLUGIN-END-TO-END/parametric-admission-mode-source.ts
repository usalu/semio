import {readFileSync} from "node:fs";
import {dirname, relative, resolve} from "node:path";
import {createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1, rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
const root=process.cwd(), base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const manifests=["📜️declaration/🧩️app/📦️packages/🦀️rust/Cargo.toml", "🧵️instance/👷️jobs/📦️packages/🦀️rust/Cargo.toml", "⏯️tool-run/🧵️instance/📦️packages/🦀️rust/Cargo.toml", "📦️packages/🦀️rust/Cargo.toml"];
let failed=false;
for(const path of manifests){const manifest=resolve(root,base,path);const doc=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any;
for(const test of [false,true]){const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort","debug_assertions",...(["8","16","32","64","ptr"].map(x=>"target_has_atomic="+x)),...(test?["test"]:[])];
const inputs=await readRustSourceClosureV1([resolve(dirname(manifest),doc.lib.path)],root,cfg,async path=>{try{return readFileSync(path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
const counts=rustSourceCountsV1(inputs);const maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:doc.lib.name??doc.package.name.replaceAll("-","_"),kind:test?"test":"library"});
const pass=counts.bytes<=maximum.maxSourceBytes&&counts.files<=maximum.maxSourceFiles&&counts.lines<=maximum.maxActiveLines&&counts.embedded.bytes<=rustEmbeddedCeilingV1.bytes&&counts.embedded.files<=rustEmbeddedCeilingV1.files;console.log(JSON.stringify({package:doc.package.name,test,counts,maximum,pass}));failed||=!pass;}}
if(failed)process.exitCode=1;
