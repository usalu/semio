import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./required-react.json" with {type:"json"};

test("React activation retains the actual required boot closure for Flow",()=>{
 const path=new URL("../🟦️.ts",import.meta.url),file=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true),db=new Database(":memory:");
 let expression:ts.Expression|undefined;const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(file)==="required"&&node.initializer&&node.initializer.getText(file).includes("componentIds"))expression=node.initializer;ts.forEachChild(node,visit);};visit(file);expect(expression).toBeDefined();
 const select=new Function("request","componentIds",`return ${expression!.getText(file)}`) as (request:{variant:string},ids:Set<string>)=>Set<string>|undefined,ids=new Set(["flow","flow-extension-bim"]);
 try{for(const row of rows){const oracle=db.query<{required:number},[string]>("SELECT ? IN ('flow','sourcing','generation3d','cad') AS required").get(row.variant)!;expect(Boolean(select({variant:row.variant},ids))).toBe(row.required);expect(Number(row.required)).toBe(oracle.required);if(row.required)expect(select({variant:row.variant},ids)).toBe(ids);}}finally{db.close();}
});
