import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {withReceivedImplementationPinV1} from "../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import ts from "typescript";
import * as birth from "../../../../../../../../../../📜️script.ts";
import cases from "./birth-order.json" with {type:"json"};

test("root ingress imports and executes its birth capacity owner",async()=>{
 let called=false;
 await birth.withRootPlaygroundBirthCapacityV1(["dev","mcp","stdio","os"],{},async()=>{throw Error("unexpected guard")},async()=>{called=true});
 using db=new Database(":memory:");expect(db.query("select ?1 as called").get(+called)).toEqual({called:1});
});

test("fresh React cut holds root capacity across birth and dispatch",async()=>{
 using db=new Database(":memory:");
 for(const row of cases){
  const parsed=row.argv.includes("--serve-existing"),cut=row.argv.some(x=>x==="--source-cut"||x.startsWith("--source-cut="));
  const oracle=db.query("select ?1=1 and ?2=0 and ?3=0 and not (?4='layout' and ?5='prototype' and ?6=1) guarded").get(cut?1:0,row.received?1:0,parsed?1:0,row.argv[2],row.argv[4],row.argv.some(x=>/^--source-cut=[0-9a-f]{64}$/u.test(x))?1:0) as {guarded:number};expect(Boolean(oracle.guarded),row.name).toBe(row.guarded);
  const events:string[]=[],environment=row.received?{SEMIO_SCRIPT_PROCESS_INVOCATION:"issued"}:{};
  await birth.withRootPlaygroundBirthCapacityV1(row.argv,environment,async run=>{events.push("admit");try{return await run({SEMIO_HOST_CAPACITY_GRANT:"held"});}finally{events.push("release");}},async(admitted,guarded)=>{events.push("birth");expect(guarded).toBe(row.guarded);expect(admitted.SEMIO_HOST_CAPACITY_GRANT).toBe(row.guarded?"held":undefined);events.push("dispatch");});
  expect(events,row.name).toEqual(row.guarded?["admit","birth","dispatch","release"]:["birth","dispatch"]);
 }
});

test("failed birth releases the root grant",async()=>{
 const events:string[]=[];await expect(birth.withRootPlaygroundBirthCapacityV1(["dev","playground","stdio-pdf-1-7","react","prototype","--source-cut"],{},async run=>{events.push("admit");try{return await run({});}finally{events.push("release");}},async()=>{events.push("birth");throw Error("cancelled");})).rejects.toThrow("cancelled");
 expect(events).toEqual(["admit","birth","release"]);
});

test("root entry guards the actual birth and dispatch boundary",()=>{
 const tree=ts.createSourceFile("script.ts",readFileSync("📜️script.ts","utf8"),ts.ScriptTarget.Latest,true);let found:ts.CallExpression|undefined;
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="withRootPlaygroundBirthCapacityV1")found=node;ts.forEachChild(node,visit);};visit(tree);
 expect(found).toBeDefined();const args=found!.arguments;expect(args[2]!.getText(tree)).toContain("withRootCommandCapacityV1");
 const body=args[3]!.getText(tree);expect(body).toContain("prepareRootPlaygroundBirthV1(args, birthEnvironment");expect(body).toContain("if (birthGuarded) return dispatch(birthCapacity, undefined)");expect(body.indexOf("prepareRootPlaygroundBirthV1")).toBeLessThan(body.indexOf("if (birthGuarded)"));
});

test("root entry owns birth guard under received implementation pin",async()=>{
 const events:string[]=[];
 await withReceivedImplementationPinV1(async()=>{
  const entry=await import("../../../../../../../../../../📜️script.ts");
  await entry.withRootPlaygroundBirthCapacityV1(["dev","playground","stdio-pdf-1-7","react","prototype","--source-cut"],{},async run=>{events.push("admit");try{return await run({SEMIO_HOST_CAPACITY_GRANT:"held"});}finally{events.push("release");}},async(admitted,guarded)=>{expect(guarded).toBe(true);expect(admitted.SEMIO_HOST_CAPACITY_GRANT).toBe("held");events.push("birth");});
 });
 expect(events).toEqual(["admit","birth","release"]);
});
