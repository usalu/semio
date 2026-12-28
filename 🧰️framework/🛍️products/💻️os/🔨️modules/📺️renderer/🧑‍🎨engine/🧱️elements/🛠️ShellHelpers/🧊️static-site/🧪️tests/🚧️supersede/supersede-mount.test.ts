import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import ts from "typescript";
import {readFileSync} from "node:fs";
import cases from "./mount-cases.json" with {type:"json"};
import {SupersedeGateV1} from "../../🚧️supersede/🟦️.ts";

test("the shell mounts one subscriber to its own gate and locale",()=>{
 const source=readFileSync(new URL("../../../../🏛️ShellHost/🟦️.tsx",import.meta.url),"utf8"),file=ts.createSourceFile("shell.tsx",source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX),mounts:ts.JsxSelfClosingElement[]=[];
 const visit=(node:ts.Node)=>{if(ts.isJsxSelfClosingElement(node)&&node.tagName.getText(file)==="SupersedeDialogV1")mounts.push(node);ts.forEachChild(node,visit)};visit(file);
 expect(mounts).toHaveLength(1);const attrs=mounts[0]!.attributes.properties.filter(ts.isJsxAttribute);expect(attrs.find(a=>a.name.getText(file)==="gate")?.initializer?.getText(file)).toBe("{supersedeGate}");expect(attrs.find(a=>a.name.getText(file)==="locale")?.initializer?.getText(file)).toBe("{uiLocale}");
});

test("the mounted gate choice contract agrees with a relational oracle",async()=>{
 const db=new Database(":memory:");try{for(const row of cases){const gate=new SupersedeGateV1();gate.connect({capture:()=>({name:"Plan",alive:()=>true,current:()=>true,atRisk:async()=>true,save:async()=>row.save as "saved"|"failed"})});let seen=0;gate.subscribe(()=>{const prompt=gate.current();if(prompt)queueMicrotask(()=>prompt.answer(seen++===0?row.choice as "save"|"continue"|"cancel":"cancel"));});let oracle=db.query("select (?1='continue' or (?1='save' and ?2='saved')) allowed").get(row.choice,row.save) as {allowed:number};expect(await gate.allow()).toBe(Boolean(oracle.allowed));expect(Boolean(oracle.allowed)).toBe(row.allowed);}}finally{db.close();}
});
