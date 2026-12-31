import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1,rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
const root=process.cwd(),stage=readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated/door-native-carrier"),readLandPolicyV1());
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const [path,bytes] of stage.changeset.bytes){if(path.endsWith(".rs")&&parser.parse(new TextDecoder().decode(bytes)).rootNode.hasError())throw Error(`Rust grammar error: ${path}`)}
const energy="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any",engine="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔋️model",owners=[engine,energy+"/🧬️schema/🔺️diff/🩹️patch",energy+"/🧬️schema/🔺️diff",energy+"/🧬️schema/📸️snapshot/🧳️state",energy+"/🧬️schema/📸️snapshot",energy+"/🚪️io/📥️import",energy+"/🚪️io/📤️export",energy+"/🚪️io"];
let failures=0;for(const [path,bytes] of stage.changeset.bytes)if(path.endsWith(".json"))JSON.parse(new TextDecoder().decode(bytes));
for(const ownerPath of owners)for(const test of [false,true]){
 const owner=resolve(root,ownerPath),manifest=resolve(owner,"📦️packages/🦀️rust/Cargo.toml"),bytes=stage.changeset.bytes.get(relative(root,manifest)),doc=Bun.TOML.parse(bytes?Buffer.from(bytes).toString():readFileSync(manifest,"utf8")) as any;
 const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=unwind",...["8","16","32","64","ptr"].map(n=>`target_has_atomic=${n}`),...(test?["test","debug_assertions"]:[])];
 const inputs=await readRustSourceClosureV1([resolve(owner,"🦀️.rs")],root,cfg,async path=>{const bytes=stage.changeset.bytes.get(relative(root,path));if(bytes)return Buffer.from(bytes);try{return readFileSync(path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
 const counts=rustSourceCountsV1(inputs),maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:doc.package.name.replaceAll("-","_"),kind:test?"test":"lib"});let exceeded=counts.bytes>maximum.maxSourceBytes||counts.files>maximum.maxSourceFiles||counts.lines>maximum.maxActiveLines||counts.embedded.bytes>rustEmbeddedCeilingV1.bytes||counts.embedded.files>rustEmbeddedCeilingV1.files;console.log(JSON.stringify({owner:doc.package.name,test,counts,maximum,exceeded}));if(exceeded)failures++;
}if(failures)throw Error(`Source boundaries exceeded: ${failures}`);stage.verify();stage.verifyInputs(root);
