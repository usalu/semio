import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Parser from "web-tree-sitter";
const old="/Users/ueli/.l/3f08/c/159c5b290851",cut="/Users/ueli/.l/3f08/c/e4eedb829d55",scope="✏️s/🔌️plugins/🔋️energy";
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
const errors=(source:string)=>{const root=parser.parse(source).rootNode, result:string[]=[];function walk(node:typeof root){if(node.type==="ERROR"||node.isMissing())result.push(`${node.type}: ${node.text.slice(0,120)}`);for(const child of node.children)if(child.hasError()||child.isMissing())walk(child);}if(root.hasError())walk(root);return result;};
function duplicates(source:string) {
 const root=parser.parse(source).rootNode, seen=new Set<string>(), repeated:string[]=[];
 for(const item of root.namedChildren) {
  if(!["function_item","struct_item","enum_item","type_item","const_item","mod_item","trait_item"].includes(item.type))continue;
  const name=item.childForFieldName("name")?.text;if(!name)continue;
  const key=`${item.type}:${name}`;if(seen.has(key))repeated.push(key);else seen.add(key);
 }
 return repeated;
}
let changed=0,parsed=0,preexisting=0;const findings=[],repeated=[];
for await(const path of new Bun.Glob("**/*.rs").scan({cwd:join(cut,scope)})){
 if(path.includes("🧪️tests/")||path.includes("🧫️fixtures/"))continue;
 const source=await readFile(join(cut,scope,path),"utf8"),before=await readFile(join(old,scope,path),"utf8").catch(()=>"");
 if(source===before)continue;
 changed++;const now=errors(source),prior=new Set(errors(before));const added=now.filter(error=>!prior.has(error));
 if(added.length)findings.push({path,added});preexisting+=now.length-added.length;
 const oldDuplicates=new Set(duplicates(before)),newDuplicates=duplicates(source).filter(name=>!oldDuplicates.has(name));
 if(newDuplicates.length)repeated.push({path,newDuplicates});parsed++;
}
console.log(JSON.stringify({changed,parsed,preexisting,findings,repeated},null,2));
if(findings.length)process.exitCode=1;
