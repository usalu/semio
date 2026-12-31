import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,join} from "node:path";
import ts from "typescript";
import {bindCreatorRetirementIdentitiesV1} from "../../🧾️claim-records/🟦️.ts";

test("creator verifier accepts a consistent rebound and still requires the original sidecar",async()=>{
 const tree=ts.createSourceFile("claim.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="verifyRecoveredNativeCreatorClaimWitnessV1");if(!node)throw Error("creator verifier missing");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return verifyRecoveredNativeCreatorClaimWitnessV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const recorded={directory:{dev:"7",ino:"10",mode:16832},root:{dev:"7",ino:"11",mode:16832}},current={directory:{...recorded.directory,dev:"9"},root:{...recorded.root,dev:"9"}},parent={dev:"7",ino:"8",mode:16877},bytes=Buffer.from("sidecar"),request={directory:"/work/child",allocation:"one"},witness={...recorded,parent,request,sidecarSha256:createHash("sha256").update(bytes).digest("hex")};let content=bytes,checks=0;
 const ports={readWitness:(v:unknown)=>v,readRequest:(v:unknown)=>v,requireMaterializedPathV1:(v:string)=>v,dirname,join,same:(a:unknown,b:unknown)=>JSON.stringify(a)===JSON.stringify(b),bindCreatorRetirementIdentitiesV1,witnessData:(v:unknown)=>v,stable:(a:any,b:any)=>a.ino===b.ino&&a.mode===b.mode,identity:async(path:string)=>path==="/work"?parent:current.directory,read:async()=>({bytes:content}),createHash,protocol:{filename:"claim-",suffix:".json"},readNativeCreatorClaimRecordsV1:()=>[witness],absent:async()=>{}};
 const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
 await run(request,witness,"/work/child-retired",current,"original",()=>{checks++});expect(checks).toBeGreaterThan(0);
 await expect(run(request,witness,"/work/child-retired",null,"original",()=>{})).rejects.toThrow("Exact creator witness intent required");
 await expect(run(request,witness,"/work/child-retired",{...current,root:{...current.root,dev:"8"}},"original",()=>{})).rejects.toThrow("Exact creator witness intent required");
 content=Buffer.from("changed");await expect(run(request,witness,"/work/child-retired",current,"original",()=>{})).rejects.toThrow("sidecar digest changed");
});
