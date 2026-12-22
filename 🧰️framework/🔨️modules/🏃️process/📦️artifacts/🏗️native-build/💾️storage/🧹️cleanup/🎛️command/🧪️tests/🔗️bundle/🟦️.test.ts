import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {existsSync} from "node:fs";
import {resolve,join} from "node:path";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import fixture from "./edges.json";

test("funded retirement uses literal lazy edges recognized by the bundler",async()=>{
 const file=ts.createSourceFile("command.ts",await Bun.file(new URL("../../🟦️.ts",import.meta.url)).text(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS),seen:string[]=[];
 function visit(node:ts.Node){if(ts.isFunctionDeclaration(node)&&node.name?.text==="loadFundedRetirementV1"){function scan(item:ts.Node){if(ts.isCallExpression(item)&&item.expression.kind===ts.SyntaxKind.ImportKeyword){expect(ts.isStringLiteral(item.arguments[0])).toBe(true);if(ts.isStringLiteral(item.arguments[0]))seen.push(item.arguments[0].text);}ts.forEachChild(item,scan);}scan(node);}else ts.forEachChild(node,visit);}visit(file);
 const db=new Database(":memory:");try{const expected=(db.query("select value from json_each(?1) order by value").all(JSON.stringify(fixture.imports)) as {value:string}[]).map(x=>x.value);expect(seen.sort()).toEqual(expected);for(const path of expected)expect(existsSync(fileURLToPath(new URL(path,new URL("../../🟦️.ts",import.meta.url))))).toBe(true);}finally{db.close();}
});

test("relocated Bun bundle rejects URL-relative imports while literal imports stay lazy and resolve",async()=>{
 const directory=await mkdtemp(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-END-TO-END/🗑️generated/bundle-"));
 try{for(const kind of ["url","literal"]){const built=await Bun.build({entrypoints:[fileURLToPath(new URL(`./${kind}.ts`,import.meta.url))],target:"bun",write:false});expect(built.success).toBe(true);const path=join(directory,kind+".mjs");await writeFile(path,await built.outputs[0]!.text());delete (globalThis as any).__fundedOwnerLoads;const entry=await import(path);expect((globalThis as any).__fundedOwnerLoads).toBeUndefined();if(kind==="url")await expect(entry.load()).rejects.toThrow();else{expect(await entry.load()).toBe(7);expect((globalThis as any).__fundedOwnerLoads).toBe(1);}}}finally{delete (globalThis as any).__fundedOwnerLoads;await rm(directory,{recursive:true,force:true});}
});
