import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import {factoryBrowserLayoutV1} from "../../🟦️.ts";

test("factory intermediate paths are distinct, cut-rooted and never final module paths",()=>{
 const root="/products/cut/browser",manifests=["a/Cargo.toml","b/Cargo.toml"],db=new Database(":memory:");
 try{const rows=manifests.map(manifest=>factoryBrowserLayoutV1(root,manifest));
  for(let i=0;i<rows.length;i++){const hash=createHash("sha256").update(manifests[i]!).digest("hex").slice(0,24),row=rows[i]!;expect(row.directory).toBe(join(root,".f",hash));expect(row.receiptDirectory).toBe(join(root,".r",".f",hash));expect(row.owner).toBe(manifests[i]+":browser");}
  const count=db.query("select count(distinct value) n from json_each(?)").get(JSON.stringify(rows.map(row=>row.directory))) as {n:number};expect(count.n).toBe(rows.length);
  for(const manifest of ["../escape/Cargo.toml","/absolute/Cargo.toml","a/other.toml","a//Cargo.toml"])expect(()=>factoryBrowserLayoutV1(root,manifest)).toThrow();
 }finally{db.close();}
});

test("only an exact held shard identity selects a factory intermediate",async()=>{
 const text=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("commands.ts",text,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="preparedFactoryV1")!,code=ts.transpileModule(node.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const group={plugin:"example",shards:[{manifest:"a/Cargo.toml",package:"a-component",component:"a",apps:["a-app"]}]},port=async(proof:unknown,_invocation:unknown,_control:unknown,ids:Set<string>)=>{if(proof!==group||!ids.has(group.plugin))throw Error("forged proof");return [group];},select=new Function("requirePreparedComponentFactoryRostersV1",code+";return preparedFactoryV1")(port),work={preparedCut:group,invocation:{},control:{},target:{pluginId:"example",cratePath:"a",packageName:"a-component"}};
 expect((await select(work)).row).toEqual(group.shards[0]);expect(await select({...work,target:{...work.target,packageName:"other"}})).toBeUndefined();expect(await select({...work,preparedCut:undefined})).toBeUndefined();await expect(select({...work,preparedCut:{}})).rejects.toThrow("forged proof");
});
