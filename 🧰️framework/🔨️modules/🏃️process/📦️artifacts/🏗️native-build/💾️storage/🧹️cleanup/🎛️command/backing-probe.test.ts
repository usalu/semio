import{NATIVE_IMAGE_DETACH_POLICY_V1}from"../../🍎️image/🔁️detach/🟦️.ts";
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import ts from"typescript";
import cases from"./backing-probe.json";

function declaration(path:string,name:string):string{const source=ts.createSourceFile(path,readFileSync(new URL(path,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=source.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text===name);if(!node)throw Error(name+" missing");return node.getText(source).replace(/^export /u,"");}
const text=declaration("../../🍎️image/🔁️detach/🟦️.ts","nativeImageCensusDiagnosticsV1")+"\n"+declaration("../../🍎️image/🔁️detach/🟦️.ts","requireNativeImageCensusV1")+"\n"+declaration("./🔭️probe.ts","nativeImageOwnedProbeRunnerV1");
const js=ts.transpileModule(text+";return nativeImageOwnedProbeRunnerV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
test.each(cases)("owned backing census: $name",async row=>{
 using db=new Database(":memory:");const oracle=db.query("select (?1 is null and ?2='' and ((?3=1 and ?4='') or (?3=0 and ?4='p123\ncworker\n'))) as accepted").get(row.signal,row.stderr,row.status,row.stdout) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accept);
 let captured=0;const actual={version:1,...row},control={signal:new AbortController().signal};
 const make=new Function("captureOwnedCommandV1","captureOwnedCommandResultV1","nativeImageExitMessageV1","policy",js)(()=>{throw Error("census used tail capture");},async(_p:string,_a:unknown,_c:string,options:any)=>{captured++;expect(options.output.overflow).toBe("refuse");expect(options.control).toBe(control);return actual;},()=>"census refused",NATIVE_IMAGE_DETACH_POLICY_V1);
 const run=make("/test",control,{maximumBytes:1024,maximumLines:20}),result=run("lsof",["-F","pc","--","/test/image"],undefined,{holderCensus:true,acceptedStatuses:[0,1]});
 if(row.accept)expect(await result).toBe(row.stdout);else await expect(result).rejects.toThrow();expect(captured).toBe(1);
});
test("backing adapter is wired to the owned runner and declares both statuses",()=>{const owner=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),schema=JSON.parse(readFileSync(new URL("../../🍎️image/🔁️detach/🧬️schema/🔣️.json",import.meta.url),"utf8"));expect(owner).toContain("run:nativeImageOwnedProbeRunnerV1(scope.directory,control,limit.output)");expect(schema.definitions.Policy.const.backingHolderAcceptedStatuses).toEqual([0,1]);});


test.skipIf(process.platform!=="darwin"&&process.platform!=="linux"||!Bun.which("lsof"))("actual owned lsof returns the empty backing census",async()=>{
 const{receiveOrOpenScriptProcessInvocationV1}=await import("../../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const{scriptCompilerAdmissionControlV1}=await import("../../../../../🏗️build/🎟️capacity/🟦️.ts");
 const{nativeImageOwnedProbeRunnerV1}=await import("./🔭️probe.ts");
 const{mkdtemp,writeFile,rm}=await import("node:fs/promises");
 const{join}=await import("node:path");
 const ticket=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END");
 const temporary=await mkdtemp(join(ticket,"probe-"));
 try{const image=join(temporary,"empty.dmg");await writeFile(image,"");await receiveOrOpenScriptProcessInvocationV1(process.env,"native-backing-probe-test",async invocation=>{const control=scriptCompilerAdmissionControlV1(invocation,"native:backing-census-test",10000),run=nativeImageOwnedProbeRunnerV1(temporary,control,{maximumBytes:65536,maximumLines:4096});expect(await run("lsof",["-F","pc","--",image],undefined,{holderCensus:true,acceptedStatuses:[0,1]})).toBe("");});}finally{await rm(temporary,{recursive:true,force:true});}
});
