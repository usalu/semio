import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1,rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
const root=process.cwd(),stage=readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated/ventilation-door-proof"),readLandPolicyV1());
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const [path, bytes] of stage.changeset.bytes) if (path.includes("natural-file-law")) { const src=new TextDecoder().decode(bytes), tree=parser.parse(src); const visit=(node:any)=>{ if(node.type==="ERROR"||node.isMissing()) console.log(JSON.stringify({type:node.type,start:node.startPosition,end:node.endPosition,text:src.slice(node.startIndex,node.endIndex).slice(0,250)})); for(const child of node.children) if(child.hasError()||child.type==="ERROR"||child.isMissing()) visit(child); }; visit(tree.rootNode); }
