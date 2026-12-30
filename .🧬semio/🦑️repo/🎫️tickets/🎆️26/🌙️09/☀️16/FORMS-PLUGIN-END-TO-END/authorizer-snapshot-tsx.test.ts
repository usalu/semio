import {test,expect,mock} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

test("the snapshot compiler transforms captured TSX and JSX without reopening edited source",async()=>{
  const routing=resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const leases=resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts");
  const originals={routing:await import(routing),leases:await import(leases)};
  mock.module(routing,()=>({...originals.routing,requireIssuedResourceControlV1:()=>{}}));
  mock.module(leases,()=>({...originals.leases,checkResourceLeaseControl:()=>{}}));
  const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers");
  const {captureNxAuthorizerSourcesV1}=await import(join(base,"🟦️.ts"));
  const {snapshotNxAuthorizerSourcesV1,compileNxAuthorizerSnapshotV1}=await import(join(base,"📦️snapshot/🟦️.ts"));
  const generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});
  const root=mkdtempSync(join(generated,"loader-"));
  try{
    const control={signal:new AbortController().signal,publish:async()=>{},yieldContinuation:async()=>{}};
    for(const extension of ["tsx","jsx"]){
      const entry=`entry.${extension}`;
      writeFileSync(join(root,entry),"import {value} from './value.ts'; export const answer=value; export const view=()=> <div>{value}</div>;");
      writeFileSync(join(root,"value.ts"),"export const value: number = 42;");
      const captured=await captureNxAuthorizerSourcesV1(root,entry,control.signal);
      const snapshot=snapshotNxAuthorizerSourcesV1(captured);
      writeFileSync(join(root,"value.ts"),"export const value: number = 99;");
      const sealed=await compileNxAuthorizerSnapshotV1(root,snapshot,control as never,"runtime","module");
      expect(sealed.inputs).toEqual([entry,"value.ts"]);
      const result=await import("data:text/javascript;base64,"+Buffer.from(sealed.bytes).toString("base64"));
      expect(result.answer).toBe(42);
      const changed=structuredClone(snapshot) as {files:{base64:string}[]};
      changed.files[0].base64=Buffer.from("altered").toString("base64");
      await expect(compileNxAuthorizerSnapshotV1(root,changed,control as never,"runtime","module")).rejects.toThrow("Original captured authorizer byte identity required");
    }
  }finally{rmSync(root,{recursive:true,force:true});mock.restore();}
},30000);
