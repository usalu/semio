import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {graphRefreshCodeV1} from "../../../🕸️graph/🧬️service-code/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const FILES:Readonly<Record<string,string>>={
 "graph/🔭️read/🟦️.ts":'import {tree} from "../🔬️stall/🌳️tree/🟦️.ts";\nimport {other} from "../../other/🟦️.ts";\nexport const read=[tree,other];\n',
 "graph/🔬️stall/🟦️.ts":'export const stall=1;\n',
 "graph/🔬️stall/🌳️tree/🟦️.ts":'import limits from "./🔣️.json" with {type:"json"};\nexport const tree=limits;\n',
 "graph/🔬️stall/🌳️tree/🔣️.json":'{"limit":1}\n',
 "graph/🔬️stall/📓️.md":"notes\n",
 "other/🟦️.ts":"export const other=1;\n",
};

for(const row of cases)test("what lets a failed refresh try again: "+row.name,()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"service-code-"))),db=new Database(":memory:");let read="a";
 try{
  for(const[path,text]of Object.entries(FILES)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  const code=graphRefreshCodeV1({folder:join(root,"graph"),read:()=>read}),before=code();
  expect(code()).toBe(before);
  if(row.file==="read")read="b";else if(row.file!==null)writeFileSync(join(root,row.file),readFileSync(join(root,row.file),"utf8")+" \n");
  const {moves}=db.query("SELECT coalesce(?1='read' OR (?1 LIKE 'graph/%' AND ?1 NOT LIKE '%.md'),0) AS moves").get(row.file) as {moves:number};
  expect(code()!==before,row.name).toBe(row.moves);expect(moves===1).toBe(row.moves);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("the real service names files that exist, the rule that ends processes among them",()=>{
 const service=new URL("../../../🕸️graph/",import.meta.url),scope=JSON.parse(readFileSync(new URL("🧬️service-code/🔣️.json",service),"utf8")) as {entries:string[]};
 for(const entry of scope.entries)expect(readFileSync(new URL(entry,service),"utf8").length,entry).toBeGreaterThan(0);
 expect(scope.entries).toContain("🔬️stall/🌳️tree/🟦️.ts");
 expect(readFileSync(new URL("🟦️.ts",service),"utf8")).toContain("graphRefreshCodeV1())()");
 expect(graphRefreshCodeV1()()).toMatch(/^[0-9a-f]{64}$/u);
});
