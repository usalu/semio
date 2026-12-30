import assert from "node:assert/strict";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import ts from "typescript";
import rows from "./descriptor-pair-rollback.cases.json";
const source=readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts",import.meta.url),"utf8");
const tree=ts.createSourceFile("publisher.ts",source,ts.ScriptTarget.Latest,true);
const declaration=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="publishSemanticPair");
assert(declaration);
const publisher=ts.transpile(declaration.getText(tree),{target:ts.ScriptTarget.ES2022});
const db=new Database(":memory:");
const committed=db.query("SELECT CASE WHEN ?1 IS NULL THEN 'new-pack' WHEN ?2 THEN 'old-pack' END AS pack, CASE WHEN ?1 IS NULL THEN 'new-json' ELSE 'old-json' END AS json");
for(const row of rows){
  assert.deepEqual(Object.values(committed.get(row.failAt,Number(row.previousPack)) as object),row.expected,row.name);
  const owner=mkdtempSync(fileURLToPath(new URL("./🗑️generated/pair-rollback-",import.meta.url)));
  try {
    const pack=join(owner,"descriptor.pack"),json=join(owner,"descriptor.json");
    if(row.previousPack)writeFileSync(pack,"old-pack");
    writeFileSync(json,"old-json");
    let count=0;
    const rename=(from:string,to:string)=>{if(++count===row.failAt)throw Error("simulated rename refusal");renameSync(from,to);};
    const scope={join,copyFileSync,existsSync,mkdtempSync,readFileSync,writeFileSync,renameSync:rename,rmSync,
      DESCRIPTOR_PACK_FILENAME:"descriptor.pack",DESCRIPTOR_JSON_FILENAME:"descriptor.json"};
    const run=new Function(...Object.keys(scope),publisher+";return publishSemanticPair;")(...Object.values(scope));
    const emit=()=>run(owner,{packBytes:Buffer.from("new-pack"),jsonBytes:Buffer.from("new-json")});
    if(row.failAt)assert.throws(emit,/simulated rename refusal/,row.name);
    else assert.doesNotThrow(emit,row.name);
    assert.deepEqual([existsSync(pack)?readFileSync(pack,"utf8"):null,readFileSync(json,"utf8")],row.expected,row.name);
  }finally{rmSync(owner,{recursive:true,force:true});}
}
db.close();
console.log("Passed four exact descriptor publication failure cases against SQLite");
