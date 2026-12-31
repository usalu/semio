import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1,rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};

const root=process.cwd(),stage=resolve(import.meta.dir,"\u{1f5d1}\uFE0Fgenerated/h"),base="\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f392}\uFE0Fpack/\u{1f524}\uFE0Fjson/",source=base+"\u{1f9ee}\uFE0Fparser-and-grammar-cursor/\u{1f39f}\uFE0Fwork/\u{1f441}\uFE0Flookahead/\u{1f4cc}\uFE0Fspan/\u{1f980}\uFE0F.rs",test=base+"\u{1f9f1}\uFE0Fcore/\u{1f4e6}\uFE0Fpackages/\u{1f980}\uFE0Frust/tests/paid_span.rs";
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const p of [source,test]){const tree=parser.parse(readFileSync(resolve(stage,"tree",p),"utf8"));if(tree.rootNode.hasError())throw Error("Rust syntax "+p);}
const owner=resolve(root,base+"\u{1f9f1}\uFE0Fcore"),manifest=resolve(owner,"\u{1f4e6}\uFE0Fpackages/\u{1f980}\uFE0Frust/Cargo.toml"),doc=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any;
const cfg=["test","debug_assertions","target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=unwind",...["8","16","32","64","ptr"].map(n=>"target_has_atomic="+n)];
const inputs=await readRustSourceClosureV1([resolve(root,test)],root,cfg,async path=>{const rel=relative(root,path);try{return readFileSync(rel===source||rel===test?resolve(stage,"tree",rel):path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
const counts=rustSourceCountsV1(inputs),maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:"paid_span",kind:"test"});console.log(JSON.stringify({counts,maximum}));if(counts.bytes>maximum.maxSourceBytes||counts.files>maximum.maxSourceFiles||counts.lines>maximum.maxActiveLines||counts.embedded.bytes>rustEmbeddedCeilingV1.bytes||counts.embedded.files>rustEmbeddedCeilingV1.files)throw Error("Source boundary");
