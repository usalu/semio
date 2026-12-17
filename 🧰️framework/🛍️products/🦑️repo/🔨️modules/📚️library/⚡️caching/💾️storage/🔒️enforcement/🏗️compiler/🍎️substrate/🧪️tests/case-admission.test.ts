import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./case-admission.json" with {type:"json"};

test("compiler admits only sensitive Darwin directories while retaining other native modes",()=>{const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("compiler.ts",source,ts.ScriptTarget.Latest,true);let statement:ts.IfStatement|undefined;const visit=(node:ts.Node)=>{if(ts.isIfStatement(node)&&node.expression.getText(file).includes("mode!==DARWIN_RUST_COMPILER_SUBSTRATE_V1.caseMode"))statement=node;ts.forEachChild(node,visit);};visit(file);expect(statement).toBeDefined();const code=ts.transpileModule(statement!.getText(file),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,run=new Function("process","mode","DARWIN_RUST_COMPILER_SUBSTRATE_V1","nativeDirectoryProtocolV1",code),db=new Database(":memory:");try{for(const platform of fixture.platforms)for(const mode of fixture.modes){let accepted=true;try{run({platform},mode,{platform:"darwin",caseMode:"sensitive"},()=>({refusals:{caseInsensitive:"refused"}}));}catch{accepted=false;}const row=db.query("select not (?='darwin' and ?!='sensitive') accepted").get(platform,mode) as {accepted:number};expect(accepted).toBe(Boolean(row.accepted));}}finally{db.close();}});
