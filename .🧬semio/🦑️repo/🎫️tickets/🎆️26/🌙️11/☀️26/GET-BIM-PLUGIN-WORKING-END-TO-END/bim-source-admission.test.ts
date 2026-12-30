import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir,mkdtemp,readFile,rm,writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { observeCheckoutSourceDigestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { join } from "node:path";
import { snapshotRunV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import { snapshotTestRepoV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧪️tests/🚪️gate/🟦️.ts";
import cases from "./bim-source-admission.vectors.json";

for(const row of cases) test("the required snapshot verifier gates "+row.name,async()=>{
  const generated=join(import.meta.dirname,"🗑️generated");
  await mkdir(generated,{recursive:true});
  const dir=await mkdtemp(join(generated,"sv-")),root=join(dir,"r"),base=join(dir,"b");
  try {
    await mkdir(join(root,"🧰️framework"),{recursive:true});
    await writeFile(join(root,"package.json"),"{}");
    const probe=join(dir,"built"),output="🧰️framework/product.js",entry=join(root,"repo.mjs");
    await writeFile(entry,`import {mkdirSync,writeFileSync} from "node:fs";
mkdirSync("🧰️framework",{recursive:true});
writeFileSync(${JSON.stringify(probe)},"child");
writeFileSync(${JSON.stringify(output)},"artifact");`);
    using oracle=new Database(":memory:");
    const result=oracle.query(`select ?1<>'before' childRuns, ?1='never' publishes`).get(row.refusal) as {childRuns:number;publishes:number};
    const phases:string[]=[],reason=Error("source fixture mismatch");
    const run=snapshotRunV1({root,cwd:root,operation:["cargo"],arguments:["cargo","--","check"],entry,mode:"root",
      environment:{SEMIO_LANGUAGE:"en"},lane:"verify",publish:[output]},{
      base,heavyMembers:[],repoCommand:snapshotTestRepoV1,link:async()=>{},notice:()=>{},
      verifySource:async (receipt,phase)=>{
        phases.push(phase);
        expect(receipt.liveRoot).toBe(root);
        expect(receipt.snapshotRoot).not.toBe(root);
        if(phase===row.refusal)throw reason;
      },
    });
    if(row.refusal==="never") {
      const completed=await run;
      expect(completed.kind==="spawned"&&completed.code===0).toBe(true);
    } else await expect(run).rejects.toBe(reason);
    expect(phases).toEqual(row.phases);
    expect(await Bun.file(probe).exists()).toBe(Boolean(result.childRuns));
    expect(await Bun.file(join(root,output)).exists()).toBe(Boolean(result.publishes));
    if(result.publishes)expect(await readFile(join(root,output),"utf8")).toBe("artifact");
  } finally {await rm(dir,{recursive:true,force:true});}
},15000);

test("declared output files do not mask changes elsewhere in the source observation",async()=>{
  const generated=join(import.meta.dirname,"🗑️generated");
  await mkdir(generated,{recursive:true});
  const workspace=await mkdtemp(join(generated,"so-")),request={workspace,entries:["a"],settle:false as const},output="a/receipt.json";
  try {
    await mkdir(join(workspace,"a"));
    await writeFile(join(workspace,"a","source"),"model");
    const sha=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
    const expected=sha(`f\ta/source\t${sha("model")}\t-\n`);
    expect(await observeCheckoutSourceDigestV1(request)).toBe(expected);
    await writeFile(join(workspace,output),"receipt");
    expect(await observeCheckoutSourceDigestV1(request,[output])).toBe(expected);
    await writeFile(join(workspace,"a","unexpected"),"not a declared output");
    expect(await observeCheckoutSourceDigestV1(request,[output])).not.toBe(expected);
    await rm(join(workspace,"a","unexpected"));
    await writeFile(join(workspace,"a","source"),"changed");
    expect(await observeCheckoutSourceDigestV1(request,[output])).not.toBe(expected);
    await expect(observeCheckoutSourceDigestV1(request,["../a/source"])).rejects.toThrow();
    await rm(join(workspace,output));
    await mkdir(join(workspace,output));
    await expect(observeCheckoutSourceDigestV1(request,[output])).rejects.toThrow();
  } finally {await rm(workspace,{recursive:true,force:true});}
});
