import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import{capturedAuxiliaryRoleV1}from"../🟦️.ts";
import vector from"./🔣️.json";
const vectorPath=fileURLToPath(new URL("./🔣️.json",import.meta.url)),oraclePath=fileURLToPath(new URL("./🐍️oracle.py",import.meta.url));

/** 🧪️ The captured entry serves a worker role only for exactly that one argument, as the language-agnostic vector and its Python oracle say. */
test("the captured entry selects its auxiliary role exactly as the vector and the Python oracle do",()=>{
 const result=spawnSync(testPythonV1()??"python3",["-I",oraclePath,vectorPath],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const oracle=JSON.parse(result.stdout) as (string|null)[];
 vector.cases.forEach((row,index)=>{
  expect<string|null>(capturedAuxiliaryRoleV1(row.args)??null,row.name).toBe(row.expect);
  expect(oracle[index]??null,row.name+" (oracle)").toBe(row.expect);
 });
});

test("captured implementation root cannot replace the issued command workspace",async()=>{
 const {capturedCommandWorkspaceV1}=await import("../🪪️original/🟦️.ts"),{createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{Database}=await import("bun:sqlite"),rows=(await import("./workspace.json")).default,db=new Database(":memory:");
 try{for(const row of rows){const caps={tool:"nx",buildMode:"prototype",workspaceRoot:row.workspace,codeRoot:row.code,...row.original?{originalRoot:row.original}:{},arguments:["repo","dependencies","ensure"],selection:["repo","dependencies","ensure"],launches:[["repo","dependencies","ensure"]],native:{artifactDirectory:row.workspace,transport:{maximumBytes:1,maximumLines:1},child:{maximumElapsedMilliseconds:1},network:{offline:true}}},oracle=db.query("select ?1 as workspace").get(row.workspace) as {workspace:string};const envelope=createScriptProcessEnvelope({version:1,owner:"test-workspace",maximumElapsedMilliseconds:0},caps,Date.now());await withScriptProcessEnvelope(envelope,async invocation=>{expect(capturedCommandWorkspaceV1(invocation)).toBe(row.expected);expect(capturedCommandWorkspaceV1(invocation)).toBe(oracle.workspace);});}expect(()=>capturedCommandWorkspaceV1({capabilities:{workspaceRoot:"/foreign"}} as never)).toThrow();}finally{db.close();}
});
