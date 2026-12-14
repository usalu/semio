import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{nativeImageHdiutilProgramV1,nativeImageProgramV1}from"../🟦️.ts";
const image=join(import.meta.dir,"../..");
const schemas=["🧩️shard","📈️grow","👟️kick"].map(name=>join(image,name,"🧬️schema/🔣️.json")).concat(join(image,"../🧬️schema/🔣️.json"));
test("the program id of an authored schema resolves to the pinned absolute path and an unknown id is refused",()=>{
 expect(nativeImageProgramV1("disk-image-utility")).toBe(nativeImageHdiutilProgramV1);expect(nativeImageProgramV1("disk-image-utility").startsWith("/")).toBe(true);
 expect(()=>nativeImageProgramV1("/usr/bin/hdiutil")).toThrow("Unknown disk image program id");
});
test("no image schema carries the absolute path of the disk image tool, every one names its program id",()=>{
 for(const path of schemas){const text=readFileSync(path,"utf8");expect(text.includes("/usr/bin/hdiutil"),path).toBe(false);}
 for(const path of schemas.slice(0,3))expect(readFileSync(path,"utf8").includes('"disk-image-utility"'),path).toBe(true);
});
