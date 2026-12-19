import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";
import cases from "./persistent-opening.json" with {type:"json"};

test("every cache partition opens under normal custody and the host fit, never through an inactive reset", async () => {
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("reset.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="openRepositoryCachePartitionV1");
 if(!node)throw Error("actual partition opener required");
 const js=ts.transpile(node.getText(tree).replace(/^export /u,""),{target:ts.ScriptTarget.ES2022}),db=new Database(":memory:");
 try { for(const row of cases){
  const calls:string[]=[];const requireFit=(_workspace:string,id:string)=>{calls.push("fit");if(!["state","products","rust","leases"].includes(id))throw Error("unknown");};
  const create=new Function("checkResourceLeaseControl","repositoryPartitionBornV1","RepositoryCacheImageAbsentErrorV1","requireRepositoryPartitionFitsHostV1","openRepositoryCachePartitionAttemptV1","process","rustPartitionPlacementV1",js+";return openRepositoryCachePartitionV1");
  const fn=create(()=>calls.push("custody"),()=>true,Error,requireFit,async()=>{calls.push("open");return "open"},{platform:row.platform},()=>undefined);
  let result;try{result=await fn("/workspace",row.id,{});}catch{result="refuse";}
  const oracle=db.query("select case when ?1 not in (\"state\",\"products\",\"rust\",\"leases\") then \"refuse\" else \"open\" end as route").get(row.id) as {route:string};
  expect(result).toBe(row.route);expect(result).toBe(oracle.route);expect(calls.slice(0,2)).toEqual(["custody","fit"]);
 }} finally {db.close();}
});
