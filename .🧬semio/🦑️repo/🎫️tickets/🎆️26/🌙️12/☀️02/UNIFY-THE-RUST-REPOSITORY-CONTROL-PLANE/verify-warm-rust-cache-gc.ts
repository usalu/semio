import {test,expect} from "bun:test";
import {join} from "node:path";
import {lstat} from "node:fs/promises";
const L="./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const {privateRepositoryWorkspaceV1}=await import(L+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {createIssuedResourceControlV1}=await import("./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {withRepositoryCommandDiagnosticsV1}=await import(L+"/🏗️build/⌨️command/📥️context/🟦️.ts");
const {runCacheLedgerV1}=await import(L+"/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts");
const {machineOutputV1}=await import("./🧰️framework/🔨️modules/🏃️process/🏗️build/📤️output/🟦️.ts");
test("Cargo cache GC retains actual published Rust image custody",async()=>{
 const workspace=await privateRepositoryWorkspaceV1("store"),root=workspace.root;
 const receipt=join(root,".cache/b/r/image.json"),before=await lstat(receipt);
 const originalWrite=machineOutputV1.write,lines:string[]=[];
 machineOutputV1.write=(line)=>lines.push(String(line));
 const args=["cache","gc","--area=unit-cache","--dry-run","--lang=en"];
 try{await workspace.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"cache:private-warm-gc",0);
  await withRepositoryCommandDiagnosticsV1(root,original,control,phase=>runCacheLedgerV1(root,args.slice(1),original,phase));
 },{owner:"private-warm-cargo-gc",maximumElapsedMilliseconds:45000,arguments:args});}
 finally{machineOutputV1.write=originalWrite;}
 const report=lines.join("");
 expect(report).toContain("cargo reports:");
 expect(report).not.toContain("compiler image is not mounted");
 expect(report).not.toContain("cargo reports: failed");
 expect((await lstat(receipt)).ino).toBe(before.ino);
 process.stdout.write(report);
},60000);
