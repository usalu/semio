import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,symlinkSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import fixture from "./physical-extent.json" with {type:"json"};
import {comparePhysicalSourceExtentV1} from "../🟦️.ts";
test("physical extent admits exact bytes and rejects extras and links",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"extent-")),signal=new AbortController().signal;try{
 mkdirSync(join(root,"dir"));writeFileSync(join(root,"dir","a"),fixture.content);const sha256=createHash("sha256").update(fixture.content).digest("hex"),entries=[{path:"dir",kind:"directory" as const,present:true,files:[{path:"dir/a",sha256,executable:false}]}];
 expect(await comparePhysicalSourceExtentV1(root,root,entries,signal,()=>{})).toBe(fixture.checks.original);writeFileSync(join(root,"dir","extra"),"x");expect(await comparePhysicalSourceExtentV1(root,root,entries,signal,()=>{})).toBe(fixture.checks.extra);rmSync(join(root,"dir","extra"));rmSync(join(root,"dir","a"));symlinkSync("../missing",join(root,"dir","a"));expect(await comparePhysicalSourceExtentV1(root,root,entries,signal,()=>{})).toBe(fixture.checks.symlink);rmSync(join(root,"dir","a"));writeFileSync(join(root,"dir","a"),"changed");expect(await comparePhysicalSourceExtentV1(root,root,entries,signal,()=>{})).toBe(fixture.checks.modified);expect(await comparePhysicalSourceExtentV1(root,root,[{path:"missing",kind:"file",present:false,files:[]}],signal,()=>{})).toBe(fixture.checks.absent);
 }finally{rmSync(root,{recursive:true,force:true});}
});
