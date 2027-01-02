import Parser from "web-tree-sitter";
import {readFileSync,existsSync} from "node:fs";
import {createHash} from "node:crypto";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/";
const src=root+"🦀️.rs", dst=root+"🌐️browser.rs";
const pin="46ad71f750ad5d7b3df98f04657f6e7bc4c388cdf75603590ffe75528ad4d0ec";
export async function build(){
 const before=readFileSync(src,"utf8");if(createHash("sha256").update(before).digest("hex")!==pin||existsSync(dst))throw Error("preimage changed");
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 const tree=parser.parse(before);if(tree.rootNode.hasError())throw Error("original grammar error");
 const lines=before.split("\n"), blocks:{start:number,end:number,name:string}[]=[];
 for(const n of tree.rootNode.namedChildren)if(n.type==="impl_item"&&n.text.startsWith("impl ProgramBridgeEntry")){
  const b=n.childForFieldName("body")!;
  for(let i=0;i<b.namedChildCount;i++){const x=b.namedChild(i)!;if(x.type!=="attribute_item"||!x.text.includes("target_arch")||!x.text.includes("wasm32")||x.text.includes("not("))continue;
   let k=i+1;while(b.namedChild(k)?.type==="attribute_item")k++;const y=b.namedChild(k);if(y?.type!=="function_item")continue;
   let start=x.startPosition.row;while(start>0&&lines[start-1].trimStart().startsWith("///"))start--;
   blocks.push({start,end:y.endPosition.row+1,name:y.childForFieldName("name")!.text});
  }
 }
 if(blocks.length!==10||new Set(blocks.map(x=>x.name)).size!==10)throw Error("unexpected browser methods");
 const snippets=blocks.map(({start,end,name})=>{let text=lines.slice(start,end).join("\n");if(["js_bridge","take_js_settlements"].includes(name))text=text.replace("pub(super) fn","pub(in super::super) fn");return text});
 for(const b of [...blocks].reverse())lines.splice(b.start,b.end-b.start);
 const marker="use super::*;";const after=lines.join("\n").replace(marker,marker+"\n\n#[cfg(target_arch = \"wasm32\")]\n#[path = \"🌐️browser.rs\"]\nmod browser;");
 const browser="//! 🌐️ Browser-only ProgramBridge entry methods.\nuse super::*;\n\nimpl ProgramBridgeEntry {\n"+snippets.join("\n\n")+"\n}\n";
 for(const content of [after,browser]){const n=parser.parse(content);if(n.rootNode.hasError())throw Error("staged grammar error");n.delete()}
 tree.delete();parser.delete();return new Map([[src,{before,after}],[dst,{before:"",after:browser}]]);
}
if(import.meta.main){const m=await build();console.log(JSON.stringify([...m].map(([path,x])=>({path,before:Buffer.byteLength(x.before),after:Buffer.byteLength(x.after)})),null,2))}
