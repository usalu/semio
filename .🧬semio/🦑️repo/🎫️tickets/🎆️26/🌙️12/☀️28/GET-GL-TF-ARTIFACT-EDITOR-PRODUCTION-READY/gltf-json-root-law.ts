import assert from "node:assert/strict";
import {readdir} from "node:fs/promises";
import {join} from "node:path";
import Parser from "web-tree-sitter";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any";
const schema=await Bun.file(`${root}/🧬️schema/📸️snapshot/🔣️.json`).json();
const law=await Bun.file(`${root}/🚪️io/💾️binary/📸️snapshot/📦️pack/borrowed-json-roots.json`).json();
const expected=law.owners.flatMap((owner:string)=>law.fields.map((field:string)=>`${owner}.${field}`)).sort();
assert.equal(new Set(expected).size,expected.length);
const declared=new Set<string>();
for(const [owner,value] of Object.entries(schema.$defs) as [string,any][]){
  const branches=value.oneOf??[value];
  for(const branch of branches){
    for(const [field,shape] of Object.entries(branch.properties??{}) as [string,any][]){
      if(shape.$ref==="#/$defs/GltfJson") declared.add(`${owner}.${field}`);
    }
  }
}
assert.deepEqual([...declared].sort(),expected,"schema root owners");
for(const branch of schema.$defs.GltfCamera.oneOf) for(const field of law.fields) assert.equal(branch.properties[field].$ref,"#/$defs/GltfJson");
const paths=new Set<string>();
function visitSchema(value:any,path:string,seen:Set<string>):void{
 if(!value||typeof value!=="object")return;
 if(value.$ref==="#/$defs/GltfJson"){paths.add(path);return;}
 if(typeof value.$ref==="string"&&value.$ref.startsWith("#/$defs/")){
  const name=value.$ref.slice("#/$defs/".length);
  if(!seen.has(name))visitSchema(schema.$defs[name],path,new Set([...seen,name]));
 }
 for(const [name,child] of Object.entries(value.properties??{}))visitSchema(child,`${path}/${name}`,seen);
 if(value.items&&!Array.isArray(value.items))visitSchema(value.items,`${path}/*`,seen);
 for(const branch of [...(value.oneOf??[]),...(value.anyOf??[])])visitSchema(branch,path,seen);
}
visitSchema({$ref:"#/$defs/GltfDocument"},"/document",new Set());
const expectedPaths=law.paths.flatMap((path:string)=>law.fields.map((field:string)=>`${path}/${field}`)).sort();
assert.equal(new Set(expectedPaths).size,expectedPaths.length);
assert.deepEqual([...paths].sort(),expectedPaths,"reachable schema paths");
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const source=`${root}/🧬️schema/📸️snapshot`;
async function files(dir:string):Promise<string[]>{const result:string[]=[];for(const entry of await readdir(dir,{withFileTypes:true})){if(entry.isDirectory()&&!entry.name.includes("tests")&&!entry.name.includes("packages"))result.push(...await files(join(dir,entry.name)));else if(entry.isFile()&&entry.name.endsWith(".rs"))result.push(join(dir,entry.name));}return result;}
const actual:string[]=[];
for(const file of await files(source)){
 const tree=parser.parse(await Bun.file(file).text());
 const visit=(node:Parser.SyntaxNode)=>{
  if(node.type==="struct_item"){
   const name=node.childForFieldName("name")?.text;
   const body=node.childForFieldName("body");
   for(const field of body?.namedChildren??[]){
    if(field.type==="field_declaration"&&field.childForFieldName("type")?.text.replace(/\s/g,"")==="Option<GltfJson>") actual.push(`${name}.${field.childForFieldName("name")?.text}`);
   }
  }
  node.namedChildren.forEach(visit);
 };
 visit(tree.rootNode);tree.delete();
}
parser.delete();
assert.deepEqual(actual.sort(),expected,"Rust root owners");
console.log(`Schema and Rust agree on ${law.owners.length} owners, ${expected.length} fields, and ${expectedPaths.length} reachable paths.`);
