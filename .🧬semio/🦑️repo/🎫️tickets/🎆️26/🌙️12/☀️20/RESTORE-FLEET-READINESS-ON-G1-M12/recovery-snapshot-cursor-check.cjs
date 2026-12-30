const assert=require("node:assert/strict");
const {readFileSync}=require("node:fs");
const {join,resolve}=require("node:path");
const Ajv=require("ajv");
const {parseTree,getNodeValue}=require("jsonc-parser");
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const fixtures=read(join(__dirname,"recovery-snapshot-cursor-cases.json"));
const checkpoint=read(join(__dirname,"recovery-checkpoint-cases.json")).baseline.document;
const journal=read(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🧬️schema/🔣️.json"));
const isSnapshot=new Ajv({strict:false}).compile({$ref:"#/definitions/Snapshot",definitions:journal.definitions});

function noDuplicates(node){
 if(node.type==="object"){
  const properties=node.children??[];
  const keys=properties.map(({children})=>children[0].value);
  if(new Set(keys).size!==keys.length)return false;
 }
 return (node.children??[]).every(noDuplicates);
}

for(const {name,wire,accepted} of fixtures){
 const errors=[],tree=parseTree(wire,errors,{disallowComments:true,allowTrailingComma:false});
 const snapshot=tree&&errors.length===0&&noDuplicates(tree)?getNodeValue(tree):null;
 let match=false;
 if(snapshot!==null&&isSnapshot(snapshot)){
  const remaining=new Map(Object.entries(snapshot.cursors));
  match=Object.entries(checkpoint.heads).every(([origin,head])=>{
   const cursor=remaining.get(origin);
   remaining.delete(origin);
   return cursor!==undefined&&cursor.segment===(head.kind==="empty"?0:head.segment)&&cursor.bytes===(head.kind==="empty"?0:head.bytes);
  })&&remaining.size===0;
 }
 assert.equal(match,accepted,name);
}
console.log(JSON.stringify({parser:"jsonc-parser",schema:"Ajv",cursorCases:fixtures.length}));
