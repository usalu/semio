import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {EventEmitter} from "node:events";
import {readFileSync} from "node:fs";
import ts from "typescript";
import Ajv from "ajv";
import cases from "./close.json" with {type:"json"};

test("Cargo close settles its real status when diagnostic projection throws",async()=>{
 const valid=new Ajv().compile({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:1,items:{type:"object",required:["code","signal","projectionThrows","status"],properties:{code:{type:["integer","null"]},signal:{type:["string","null"]},projectionThrows:{type:"boolean"},status:{type:"integer"}},additionalProperties:false}}},additionalProperties:false});
 expect(valid(cases)).toBe(true);
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("native.ts",source,ts.ScriptTarget.Latest,true),nodes:ts.Node[]=[];
 const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(file)==="launchFailed")nodes.push(node.parent.parent);if(ts.isExpressionStatement(node)&&node.getText(file).startsWith("status=new Promise<number>"))nodes.push(node);ts.forEachChild(node,visit)};visit(file);expect(nodes).toHaveLength(2);
 const fragment=nodes.map(node=>node.getText(file)).join("\n").replace(/diagnostics:\s*BoundedDiagnosticsV1=undefined as unknown as BoundedDiagnosticsV1/,"diagnostics=provided"),js=ts.transpileModule(`return async function(child,provided){let status;${fragment}return await status;}`,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const run=new Function(js)() as (child:EventEmitter,diagnostics:{processExit:(code:number|null,signal:string|null)=>void})=>Promise<number>;
 const db=new Database(":memory:");try{for(const row of cases.cases){const child=new EventEmitter(),pending=run(child,{processExit(){if(row.projectionThrows)throw Error("projection")}});child.emit("close",row.code,row.signal);const expected=(db.query("select coalesce(?,1) as status").get(row.code) as {status:number}).status;expect(await pending).toBe(expected);expect(expected).toBe(row.status)}}finally{db.close()}
});
