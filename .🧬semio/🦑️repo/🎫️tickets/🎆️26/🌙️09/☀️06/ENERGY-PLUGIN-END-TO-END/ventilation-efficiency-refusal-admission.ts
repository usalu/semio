import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1,rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
const root=process.cwd(),base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const part of ["🎮️commands/🦀️.rs","🕹️interaction/🗂️catalogue/🦀️.rs","🕹️interaction/🗂️catalogue/🧪️tests/🔬️unit/🦀️.rs","🧮️reduce-and-helpers/🦀️.rs","📄️natural-file/🦀️.rs"])if(parser.parse(readFileSync(resolve(root,base,part),"utf8")).rootNode.hasError())throw Error(`Rust grammar: ${part}`);
for(const [part,test] of [["🎮️commands",false],["🎮️commands",true],["🕹️interaction",false],["🕹️interaction",true],["🔀️file-transfer",false],["🔀️file-transfer",true],["",false]] as const){
 const owner=resolve(root,base,part),manifest=resolve(owner,"📦️packages/🦀️rust/Cargo.toml"),doc=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any;
 const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=unwind",...["8","16","32","64","ptr"].map(n=>`target_has_atomic=${n}`),...(test?["test","debug_assertions"]:[])];
 const inputs=await readRustSourceClosureV1([resolve(owner,"🦀️.rs")],root,cfg,async path=>{try{return readFileSync(path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
 const counts=rustSourceCountsV1(inputs),maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:doc.package.name.replaceAll("-","_"),kind:test?"test":"lib"});console.log(JSON.stringify({part:part||"editor",test,counts,maximum}));
 if(counts.bytes>maximum.maxSourceBytes||counts.files>maximum.maxSourceFiles||counts.lines>maximum.maxActiveLines||counts.embedded.bytes>rustEmbeddedCeilingV1.bytes||counts.embedded.files>rustEmbeddedCeilingV1.files)throw Error(`Source boundary ${part} ${test}`);
}
