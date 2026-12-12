import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./browser-retained-whole-vectors.json" with {type:"json"};
import schema from "./browser-retained-whole-vectors.schema.json" with {type:"json"};
test("whole demand reservation binds source and remains held for all stage work",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const file=readFileSync(new URL("./browser-retained-whole-admission.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("whole.ts",file,ts.ScriptTarget.Latest,true),nodes=tree.statements.filter(n=>!ts.isImportDeclaration(n)&&!ts.isTypeAliasDeclaration(n)),code=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return {withRetainedBrowserAdmissionV1,requireRetainedBrowserAdmissionV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){let ran=false,held=false,released=false,memory:any;const source={},model={},invocation={},abort=new AbortController(),control={signal:abort.signal};if(row.mode==="cancel")abort.abort();
 const ports={join,BUILD_HOST_CAPACITY_POLICY_V1:{enabled:true},stageMemoryBytesV1:(_stage:string,size:number)=>1048576+size,requireRetainedBrowserModelV1:()=>({source,model:{intent:{pluginId:"bim",cratePath:"hub/bim"},receipt:{wasmBytes:10}}}),requireRetainedBrowserSourceV1:()=>({sourceRoot:"/cut"}),componentStageTargetV1:()=>({packageName:"pkg"}),withRootCommandCapacityV1:async(_label:any,body:any,options:any)=>{expect(options.environment.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();expect(options.retainReservation).toBe(true);if(row.mode==="refuse"||row.mode==="cancel")throw Error("refused");held=true;try{return await body(row.mode==="wrong-grant"?{}:{SEMIO_HOST_CAPACITY_GRANT:"new"});}finally{released=true;held=false;}}},api=new Function(...Object.keys(ports),code)(...Object.values(ports));let ok=true;
 try{await api.withRetainedBrowserAdmissionV1(invocation,source,model,control,{SEMIO_HOST_CAPACITY_GRANT:"old"},async(value:any,env:any)=>{memory=value;expect(held).toBe(true);expect(env.SEMIO_HOST_CAPACITY_GRANT).toBe("new");if(row.mode==="foreign")api.requireRetainedBrowserAdmissionV1(memory,{},source,model,control);await memory.hold({component:"pkg",stage:"transpile",inputBytes:row.mode==="oversize"?100000000:10},control.signal,async()=>{ran=true;expect(held).toBe(true);if(row.mode==="fail")throw Error("failed");});});}catch{ok=false;}
 expect(ok,row.mode).toBe(row.ok);expect(ran,row.mode).toBe(row.ran);expect(ok).toBe(Boolean((db.query("select ?1 = 'ok' as allowed").get(row.mode) as any).allowed));if(memory)expect(()=>api.requireRetainedBrowserAdmissionV1(memory,invocation,source,model,control)).toThrow();if(ran)expect(released).toBe(true);
 }}finally{db.close();}
});

