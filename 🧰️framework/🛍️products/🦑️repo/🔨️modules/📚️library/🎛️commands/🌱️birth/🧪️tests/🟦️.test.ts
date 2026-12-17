import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {SCRIPT_PROCESS_INVOCATION_ENV} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {prepareRootPlaygroundBirthV1} from "../🟦️.ts";

test("fresh valid playground birth completes before root admission and reuses its result",async()=>{
 const events:string[]=[],capabilities={launches:["generated"]};
 const prepared=await prepareRootPlaygroundBirthV1(["dev","playground","layout","react","prototype"],{},async()=>{events.push("generated-admitted","generated-released");return capabilities;});
 events.push("root-admitted");
 expect(prepared).toBe(capabilities);
 expect(events).toEqual(["generated-admitted","generated-released","root-admitted"]);
});

test("received, invalid and unrelated invocations do not resolve a fresh playground birth",async()=>{
 let calls=0;const resolve=async()=>{calls++;return {};};
 expect(await prepareRootPlaygroundBirthV1(["dev","playground","layout","react","prototype"],{[SCRIPT_PROCESS_INVOCATION_ENV]:"received"},resolve)).toBeUndefined();
 expect(await prepareRootPlaygroundBirthV1(["dev","playground","layout","wrong","prototype"],{},resolve)).toBeUndefined();
 expect(await prepareRootPlaygroundBirthV1(["dev","hub"],{},resolve)).toBeUndefined();
 expect(calls).toBe(0);
});

test("the workspace entry prepares the fresh playground before requesting the root grant",()=>{
 const file=new URL("../../../../../../../../📜️script.ts",import.meta.url), tree=ts.createSourceFile(file.pathname,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);
 const order:string[]=[];
 const visit=(node:ts.Node):void=>{
  if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&["prepareRootPlaygroundBirthV1","withRootCommandCapacityV1"].includes(node.expression.text))order.push(node.expression.text);
  ts.forEachChild(node,visit);
 };
 visit(tree);
 const database=new Database(":memory:");
 try{const expected=database.query("select name from (select 1 as stage, 'prepareRootPlaygroundBirthV1' as name union all select 2, 'withRootCommandCapacityV1') order by stage").all() as {name:string}[];expect(order).toEqual(expected.map(row=>row.name));}
 finally{database.close();}
});
