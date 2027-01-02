import {test,expect} from "bun:test";
import Parser from "web-tree-sitter";
import {build} from "./bridge-browser-split-stage";
test("browser method bodies survive the module move with their original accessibility",async()=>{
 const stage=[...await build()],before=stage[0][1].before,after=stage[1][1].after;
 await Parser.init();const p=new Parser();p.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 const methods=(s:string)=>{const tree=p.parse(s),m=new Map<string,string[]>();for(const n of tree.rootNode.namedChildren)if(n.type==="impl_item"&&n.text.startsWith("impl ProgramBridgeEntry"))for(const child of n.childForFieldName("body")!.namedChildren)if(child.type==="function_item")m.set(child.childForFieldName("name")!.text, [...(m.get(child.childForFieldName("name")!.text)??[]),child.text]);tree.delete();return m};
 const original=methods(before),moved=methods(after);expect(moved.size).toBe(10);for(const [name,text] of moved)expect(original.get(name)).toContain(text[0].replace("pub(in super::super) fn","pub(super) fn"));p.delete();
});
