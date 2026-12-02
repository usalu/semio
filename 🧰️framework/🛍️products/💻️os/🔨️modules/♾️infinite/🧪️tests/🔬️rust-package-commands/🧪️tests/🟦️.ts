import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {tmpdir} from "node:os";
import {repositoryLeaseDirectoryV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("font publication uses the physical machine lease directory",()=>{
 const schema={type:"array",items:{type:"object",required:["id","machine"],properties:{id:{type:"string"},machine:{type:"boolean"}},additionalProperties:false}};
 expect(new Ajv({strict:false}).validate(schema,fixture.cases)).toBe(true);
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),source=ts.createSourceFile("fonts.ts",text,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)&&node.expression.getText(source)==="acquireCompilerCapacityLeaseV1")calls.push(node);ts.forEachChild(node,visit);};visit(source);
 expect(calls).toHaveLength(1);const options=calls[0]!.arguments[0] as ts.ObjectLiteralExpression,property=options.properties.find((row):row is ts.PropertyAssignment=>ts.isPropertyAssignment(row)&&row.name.getText(source)==="directory");
 expect(property?.initializer.getText(source)).toBe("repositoryLeaseDirectoryV1(workspace)");
 const previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY,checkout=resolve(tmpdir(),"semio-font-checkout"),machine=resolve(tmpdir(),"semio-font-machine");using db=new Database(":memory:");
 try{for(const row of fixture.cases){if(row.machine)process.env.SEMIO_MACHINE_STATE_DIRECTORY=machine;else delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;const base=row.machine?machine:join(checkout,".cache"),expected=db.query<{path:string},[string,string]>("select ?1 || ?2 || 'b' || ?2 || 'l' || ?2 || 'm' || ?2 || 'data' path").get(base,sep)!.path;expect(repositoryLeaseDirectoryV1(checkout),row.id).toBe(expected);}}finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;}
});

test("font publication carries each admitted store phase",async()=>{
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),source=ts.createSourceFile("fonts.ts",text,ts.ScriptTarget.Latest,true),owner=source.statements.find((row):row is ts.ClassDeclaration=>ts.isClassDeclaration(row)&&row.name?.text==="FontsScript"),method=owner?.members.find((row):row is ts.MethodDeclaration=>ts.isMethodDeclaration(row)&&row.name.getText(source)==="run");
 if(!method?.body)throw Error("Actual font publication method required");
 const code=ts.transpileModule("return async function(args) "+method.body.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,initial={},productControl={},productPhase={},diagnosticsControl={},diagnosticsPhase={},seen:unknown[]=[];
 const mock={readNativeCallerAuthorityV1:()=>({original:{buildMode:"release"}}),scriptCompilerAdmissionControlV1:()=>initial,resolve,relative:()=>"font-owner",ROOT:"/fixture",readBuildMode:()=>"release",acquireCompilerCapacityLeaseV1:async()=>({release(){}}),repositoryLeaseDirectoryV1:()=>"lease",scriptInvocationEnvironment:()=>({}),withRepositoryCacheStoreV1:async(_workspace:unknown,id:string,_invocation:unknown,phase:unknown,body:Function)=>{if(id==="products")return body({control:productControl},productPhase);seen.push(phase);return body({control:diagnosticsControl,storage:{}},diagnosticsPhase);},withArtifactScratchV1:async(options:{phaseControl:unknown})=>{seen.push(options.phaseControl);},withArtifactDestinationTaskV1:()=>{},FONT_ASSET:"font"};
 const run=new Function(...Object.keys(mock),code)(...Object.values(mock));
 await run.call({repoRoot:"/fixture",invocation:{capabilities:{}}},[]);
 expect(seen).toHaveLength(2);expect(seen[0]).toBe(productPhase);expect(seen[1]).toBe(diagnosticsPhase);
});
