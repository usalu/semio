import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {fontPreparationActionsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
test("neutral font prerequisite order agrees with SQLite",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){const actual=fontPreparationActionsV1(row.fontMissing,row.packerMissing);expect(actual).toEqual(row.actions);const result=db.query("select case when ?1=0 then 0 when ?2=1 then 2 else 1 end as n").get(Number(row.fontMissing),Number(row.packerMissing)) as {n:number};expect(actual.length).toBe(result.n);}}finally{db.close();}
});

test("both owned routes prepare fonts before their consumers",async()=>{
 const {readFileSync}=await import("node:fs"),{resolve}=await import("node:path"),ts=(await import("typescript")).default;
 for(const row of [{file:"🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts",before:"withBuiltLocalHubHostV1"},{file:"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts",before:"ensureRendererEngines"}]){const source=readFileSync(resolve(row.file),"utf8"),tree=ts.createSourceFile(row.file,source,ts.ScriptTarget.Latest,true),calls:Record<string,number[]>={};const visit=(node:import("typescript").Node)=>{if(ts.isCallExpression(node)){const name=node.expression.getText(tree);(calls[name]??=[]).push(node.getStart(tree));}ts.forEachChild(node,visit);};visit(tree);expect(calls.ensureInfiniteFontPublicationV1?.length).toBe(1);expect(calls.ensureInfiniteFontPublicationV1![0]).toBeLessThan(calls[row.before]![0]!);if(row.file.startsWith("🌎️hub/")){let guarded=false;const find=(node:import("typescript").Node)=>{if(ts.isIfStatement(node)&&node.expression.getText(tree)==="!request.sourceCut"&&node.thenStatement.getText(tree).includes("ensureInfiniteFontPublicationV1"))guarded=true;ts.forEachChild(node,find);};find(tree);expect(guarded).toBe(true);}}
});

test("forged font Original is refused before preparation",async()=>{const {ensureInfiniteFontPublicationV1}=await import("../🟦️.ts");await expect(ensureInfiniteFontPublicationV1(process.cwd(),{} as never,"release")).rejects.toThrow();});
