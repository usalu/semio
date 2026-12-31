import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1,rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
const root=process.cwd(),stage=resolve(import.meta.dir,"🗑️generated/g"),meta=JSON.parse(readFileSync(resolve(stage,"stage.json"),"utf8"));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
const errors=(source:string)=>{const out:string[]=[];const visit=(node:any)=>{if(node.type==="ERROR"||node.isMissing())out.push(node.type+":"+node.text);else if(node.hasError())for(const child of node.children)visit(child)};visit(parser.parse(source).rootNode);return out};
for(const path of Object.keys(meta.bases)){const before=errors(readFileSync(path,"utf8")),after=errors(readFileSync(resolve(stage,"tree",path),"utf8"));if(JSON.stringify(before)!==JSON.stringify(after))throw Error(`Rust grammar drift: ${path}`);console.log(JSON.stringify({path,unchangedBaselineGrammarErrors:before.length}));}
const owner=resolve(root,"🧰️framework/🔨️modules/🎒️pack/🔤️json/🧱️core"),manifest=resolve(owner,"📦️packages/🦀️rust/Cargo.toml"),doc=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any;
for(const test of [false,true]){
 const cfg=[...(test?["test","debug_assertions"]:[]),"target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=unwind",...["8","16","32","64","ptr"].map(n=>`target_has_atomic=${n}`)];
 const inputs=await readRustSourceClosureV1([resolve(owner,"🦀️.rs")],root,cfg,async path=>{const rel=relative(root,path);try{return readFileSync(!process.env.BASELINE && rel in meta.bases?resolve(stage,"tree",rel):path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
 const counts=rustSourceCountsV1(inputs),maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:doc.package.name.replaceAll("-","_"),kind:test?"test":"lib"});console.log(JSON.stringify({test,counts,maximum}));if(!test&&(counts.bytes>maximum.maxSourceBytes||counts.files>maximum.maxSourceFiles||counts.lines>maximum.maxActiveLines||counts.embedded.bytes>rustEmbeddedCeilingV1.bytes||counts.embedded.files>rustEmbeddedCeilingV1.files))throw Error("Production source boundary");
}

const testPath="🧰️framework/🔨️modules/🎒️pack/🔤️json/🧱️core/📦️packages/🦀️rust/tests/paid_validation.rs";
const testBytes=readFileSync(resolve(stage,"tree",testPath),"utf8");if(errors(testBytes).length)throw Error("Integration Rust grammar");
const testInputs=await readRustSourceClosureV1([resolve(root,testPath)],root,["test","debug_assertions","target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=unwind",...["8","16","32","64","ptr"].map(n=>"target_has_atomic="+n)],async path=>{try{return readFileSync(relative(root,path)===testPath?resolve(stage,"tree",testPath):path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
const testCounts=rustSourceCountsV1(testInputs),testMaximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:"paid_validation",kind:"test"});console.log(JSON.stringify({integration:testPath,counts:testCounts,maximum:testMaximum}));if(testCounts.bytes>testMaximum.maxSourceBytes||testCounts.files>testMaximum.maxSourceFiles||testCounts.lines>testMaximum.maxActiveLines||testCounts.embedded.bytes>rustEmbeddedCeilingV1.bytes||testCounts.embedded.files>rustEmbeddedCeilingV1.files)throw Error("Integration source boundary");
