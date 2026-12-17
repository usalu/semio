import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {resolve,isAbsolute} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {rootDevProcessMatrixLaunchV1,rootDevProcessMatrixArtifactDirectoryV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts";
import schema from "../🧬️schema.json";
import {admitHubChildFrameV1,admitRetainedProcessMatrixFrameV1} from "../🟦️.ts";

const digest="a".repeat(64),workspace=resolve("/test/workspace"),overlay=resolve("/test/overlay"),artifacts=rootDevProcessMatrixArtifactDirectoryV1(workspace),args=["http://127.0.0.1:8789","--packages","stdio,gis,space,process","--source-cut="+digest],expected={parent:42,nonce:"b".repeat(64),workspace,overlay};
const frame={version:1,...expected,digest,args,matrix:{version:1,artifactDirectory:artifacts}};
const original=["repo","dev","process-matrix","--source-cut="+digest],hub=["repo","dev","hub",...args],browser=["repo","dev","playground","s","react","prototype","--serve-existing","--source-cut="+digest];

test("matrix frame is closed and parent/source bound",()=>{
 const check=new Ajv().compile(schema);expect(check(frame)).toBe(true);expect(admitHubChildFrameV1(frame,expected)).toEqual(frame);
 for(const row of [{...frame,matrix:{...frame.matrix,extra:true}},{...frame,parent:43},{...frame,digest:"c".repeat(64)}])expect(()=>admitHubChildFrameV1(row,expected)).toThrow();
});

test("matrix admission requires actual original and both exact descendant grants",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("child.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="admitRetainedProcessMatrixFrameV1");if(!fn)throw Error("Matrix child admission missing");
 const code=ts.transpileModule(fn.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;let issued=true;
 const envelope={capabilities:{}};let authority:any={role:"build-orchestration",originalRoot:workspace,original:{buildMode:"release",arguments:original,selection:original,artifacts,launches:[original,hub,browser]}};
 const admit=new Function("readIssuedScriptProcessEnvelopeV1","readNativeCallerAuthorityV1","rootDevHubRequestV1","rootDevProcessMatrixLaunchV1","resolve","isAbsolute",code+";return admitRetainedProcessMatrixFrameV1")(()=>{if(!issued)throw Error("not issued");return envelope;},()=>authority,()=>({url:args[0],packages:args[2],sourceCut:true,sourceCutDigest:digest}),rootDevProcessMatrixLaunchV1,resolve,isAbsolute);
 expect(admit(frame,{})).toEqual({hub:args[0],sourceDigest:digest,artifactDirectory:artifacts});
 for(const altered of [{...authority,original:{...authority.original,launches:[original,hub]}},{...authority,original:{...authority.original,launches:[original,browser]}},{...authority,original:{...authority.original,launches:[original,hub,browser,["repo","run","other"]]}},{...authority,original:{...authority.original,artifacts:"/different"}},{...authority,original:{...authority.original,arguments:["repo","dev","hub"]}},{...authority,originalRoot:"/other"}]){const before=authority;authority=altered;expect(()=>admit(frame,{})).toThrow();authority=before;}
 expect(()=>admit({...frame,args:[...args,"--unknown"]},{})).toThrow();expect(()=>admit({...frame,matrix:{version:1,artifactDirectory:"relative"}},{})).toThrow();
 issued=false;expect(()=>admit(frame,{})).toThrow("not issued");
});

test("real admission refuses a fabricated invocation",()=>{
 expect(()=>admitRetainedProcessMatrixFrameV1(frame,{} as never)).toThrow();
});

test("prepared child checks matrix authority before stage import and preserves the Hub dispatch",()=>{
 const entry=readFileSync(new URL("../🚸️entry.ts",import.meta.url),"utf8"),guard=entry.indexOf("admitRetainedProcessMatrixFrameV1(frame,invocation)"),stage=entry.indexOf("runRetainedProcessAcceptanceV1");
 expect(guard).toBeGreaterThan(-1);expect(stage).toBeGreaterThan(guard);expect(entry).toContain("owner.run(frame.args)");
});

test("real issued envelope admits only the declared matrix and descendants",async()=>{
 const caps={workspaceRoot:workspace,codeRoot:workspace,arguments:original,selection:original,buildMode:"release",tool:"nx",artifacts,launches:[original,hub,browser],native:{artifactDirectory:resolve("/test/cargo"),transport:{maximumBytes:4096,maximumLines:128},child:{maximumElapsedMilliseconds:60000},network:{offline:false}}};
 const policy={version:1 as const,owner:"matrix-test",maximumElapsedMilliseconds:60000};
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,caps,Date.now()),async invocation=>{expect(admitRetainedProcessMatrixFrameV1(frame,invocation)).toEqual({hub:args[0],sourceDigest:digest,artifactDirectory:artifacts});});
 await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,{...caps,launches:[original,hub]},Date.now()),async invocation=>{expect(()=>admitRetainedProcessMatrixFrameV1(frame,invocation)).toThrow("matrix launch");});
});
