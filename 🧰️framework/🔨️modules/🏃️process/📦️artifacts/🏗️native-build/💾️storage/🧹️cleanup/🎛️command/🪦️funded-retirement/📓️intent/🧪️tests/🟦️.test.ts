import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync,readFileSync,linkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishFundedRetirementIntentV1,readFundedRetirementIntentV1,markFundedRetirementIntentAbsentV1,finishFundedRetirementIntentV1,type FundedRetirementIntentV1} from "../🟦️.ts";
import {capturePersistentFundedRetirementRosterV1} from "../../🟦️.ts";

test("durable original intent rejects mismatches and recovers pending publication",async()=>{
 const parent=mkdtempSync(join(tmpdir(),"semio-funded-")),directory=join(parent,"image"),check=()=>{};
 try{mkdirSync(directory);mkdirSync(join(directory,"m"));writeFileSync(join(directory,"fixed.dmg"),"image");writeFileSync(join(directory,"image.json"),"receipt");
 const request={version:1 as const,allocation:"a".repeat(32),parentIdentity:"parent",directory,filesystemBytes:4096,maximumPhysicalBytes:4096,policySha256:"b".repeat(64)};
 const allocation={id:request.allocation,owner:"owner",kind:"persistent-state" as const,bytes:4096,phase:"committed" as const,child:request};
 const roster=capturePersistentFundedRetirementRosterV1(directory),dir=roster.find(row=>row.name==="")!,mount=roster.find(row=>row.name==="m")!,identity={dev:dir.device,ino:dir.inode,mode:dir.mode};
 const claim={version:1 as const,request,sidecarSha256:"e".repeat(64),parent:identity,directory:identity,root:{dev:mount.device,ino:mount.inode,mode:mount.mode}};
 const intent:FundedRetirementIntentV1={version:1,phase:"prepared",request,allocation,receiptSha256:"c".repeat(64),stageSha256:null,claim,roster};
 writeFileSync(directory+".funded-retirement.pending",JSON.stringify(intent)+"\n");linkSync(directory+".funded-retirement.pending",directory+".funded-retirement.json");expect(await readFundedRetirementIntentV1(request,check)).toEqual(intent);await expect(publishFundedRetirementIntentV1(intent,check)).rejects.toThrow();
 await expect(markFundedRetirementIntentAbsentV1(intent,check)).rejects.toThrow();rmSync(directory,{recursive:true});writeFileSync(directory+".funded-retirement.pending",JSON.stringify({...intent,phase:"absent"})+"\n");const absent=await readFundedRetirementIntentV1(request,check);expect(absent?.phase).toBe("absent");if(!absent)throw Error("missing absent intent");
 const altered={...absent,receiptSha256:"d".repeat(64)};await expect(finishFundedRetirementIntentV1(altered,check)).rejects.toThrow();await finishFundedRetirementIntentV1(absent,check);expect(await readFundedRetirementIntentV1(request,check)).toBeUndefined();writeFileSync(directory+".funded-retirement.pending","broken");await expect(readFundedRetirementIntentV1(request,check)).rejects.toThrow();expect(readFileSync(directory+".funded-retirement.pending","utf8")).toBe("broken");
 }finally{rmSync(parent,{recursive:true,force:true})}
});
