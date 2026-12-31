import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1,rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
const root=process.cwd(),stage={changeset:{bytes:new Map<string,Uint8Array>()}};
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for(const [path,bytes] of stage.changeset.bytes){if(path.endsWith(".rs")&&parser.parse(new TextDecoder().decode(bytes)).rootNode.hasError())throw Error(`Rust grammar error: ${path}`)}
const owner=resolve(root,"✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests"),manifest=resolve(owner,"📦️packages/🦀️rust/Cargo.toml");
const doc=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any;
const cfg=["test","debug_assertions","target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=unwind",...["8","16","32","64","ptr"].map(n=>`target_has_atomic=${n}`)];
const inputs=await readRustSourceClosureV1([resolve(owner,"🦀️.rs")],root,cfg,async path=>{const bytes=stage.changeset.bytes.get(relative(root,path));if(bytes)return Buffer.from(bytes);try{return readFileSync(path)}catch{return null}},{manifestDirectory:dirname(manifest),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
const counts=rustSourceCountsV1(inputs),maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,doc.package.metadata?.semio?.["rust-source-boundary"],{manifest:relative(root,manifest),packageName:doc.package.name,target:doc.package.name.replaceAll("-","_"),kind:"test"});console.log(JSON.stringify({counts,maximum}));if(counts.bytes>maximum.maxSourceBytes||counts.files>maximum.maxSourceFiles||counts.lines>maximum.maxActiveLines||counts.embedded.bytes>rustEmbeddedCeilingV1.bytes||counts.embedded.files>rustEmbeddedCeilingV1.files)throw Error("Source boundary");

const target=readFileSync(resolve(owner,"🔬️bestest-load/🦀️.rs"),"utf8");if(parser.parse(target).rootNode.hasError())throw Error("BESTEST test grammar");
