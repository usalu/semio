import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {isAbsolute} from "node:path";
import {Database} from "bun:sqlite";
import ts from "typescript";
import cases from "./credential-pin.json" with {type:"json"};

test("the protected child runs only inside the actual executable pin callback",async()=>{
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),source=ts.createSourceFile("native.ts",text,ts.ScriptTarget.Latest,true);
 const functions=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&["nativeRunnerEnvironment","runNativeBinary"].includes(node.name?.text??""));
 const script=ts.transpileModule(functions.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return runNativeBinary;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 using db=new Database(":memory:");
 for(const row of cases){
  const events:string[]=[],control={signal:new AbortController().signal};let pinned=false;
  const ports={isAbsolute,requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},requireIssuedResourceControlRefinementV1:()=>{},readNativeCallerAuthorityV1:()=>({repositoryRoot:"/workspace"}),withRepositoryExecutablePinV1:async(_:unknown,body:(path:string,control:unknown)=>Promise<void>)=>{events.push("pin");pinned=true;try{await body(row.executable,control)}finally{pinned=false;events.push("release")}},compilerAdmissionBudgetV1:()=>0,runOwnedCommand:()=>{throw Error("unexpected default")}};
  const run=new Function(...Object.keys(ports),script)(...Object.values(ports));let accepted=true;
  try{await run(row.executable,["--plugin","s"],{SECRET_TOKEN:"remove",SEMIO_NATIVE_LAUNCH_ADMISSION:"wire"},"/workspace",{},control,async(_path:string,_args:unknown,env:Record<string,string>)=>{expect(pinned).toBe(true);expect(env.SECRET_TOKEN).toBeUndefined();expect(env.SEMIO_NATIVE_LAUNCH_ADMISSION).toBe("wire");events.push("launch")});}catch{accepted=false;}
  expect(accepted,row.name).toBe(row.admitted);expect(db.query("select substr(?1,1,1)='/' as admitted").get(row.executable)).toEqual({admitted:Number(row.admitted)});
  expect(events,row.name).toEqual(row.admitted?["pin","launch","release"]:[]);
 }
});
