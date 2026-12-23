import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./observation-journal.json";

/** 📓️ Every fixed observation port carries the journal custody its readers take before the journal turn. */
test.each(cases)("$case",async row=>{
 const source=ts.createSourceFile("fixed.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="fixedObservationPortV1");if(!node)throw Error("Fixed observation owner missing");
 const js=ts.transpileModule(node.getText(source)+";return fixedObservationPortV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,events:string[]=[],control={};
 const custody=(route:string)=>async(actual:unknown,run:(actual:unknown)=>Promise<unknown>)=>{events.push(route);return run(actual);};
 const port=new Function(js)()("/root","identity",1,custody("operation"),async()=>{},()=>{},row.custody?custody("journal"):undefined);
 expect(await port.withJournal(control,async(actual:unknown)=>actual)).toBe(control);
 using db=new Database(":memory:");const oracle=db.query("select case when ?1 then 'journal' else 'operation' end route").get(+row.custody) as {route:string};
 expect(oracle.route).toBe(row.route);expect(events).toEqual([row.route]);
});
