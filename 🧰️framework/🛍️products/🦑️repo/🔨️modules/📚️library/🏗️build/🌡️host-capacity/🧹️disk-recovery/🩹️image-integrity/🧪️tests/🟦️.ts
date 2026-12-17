/** 🧷️ Contract of the image integrity guard: growth is admitted only above the reserve, and an image with corruption symptoms is retired whole instead of being written into again.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {admitImageGrowthV1,healCorruptImagesV1,imageCorruptionSymptomV1,probeImageIntegrityV1} from "../🟦️.ts";

const GiB=1024**3,failure=(code:string)=>Object.assign(new Error(code),{code});

test("growth that fits above the reserve is admitted, growth that would eat the reserve is refused with both languages",()=>{
 expect(admitImageGrowthV1({hostFreeBytes:30*GiB,reserveBytes:22*GiB,needBytes:8*GiB}).admitted).toBe(true);
 const refused=admitImageGrowthV1({hostFreeBytes:30*GiB,reserveBytes:22*GiB,needBytes:9*GiB});
 expect(refused.admitted).toBe(false);expect(refused.headroomBytes).toBe(8*GiB);
 expect(refused.line).toContain("refused");expect(refused.line).toContain("abgelehnt");
});

test("a host below its reserve admits no growth at all, however small",()=>{
 const verdict=admitImageGrowthV1({hostFreeBytes:GiB,reserveBytes:22*GiB,needBytes:1});
 expect(verdict.headroomBytes).toBe(0);expect(verdict.admitted).toBe(false);
});

test("the corruption codes of a full backing store are symptoms and an ordinary error is not",()=>{
 for(const code of ["EILSEQ","EFAULT","EIO"])expect(imageCorruptionSymptomV1(failure(code))).toBe(code);
 expect(imageCorruptionSymptomV1(failure("ENOENT"))).toBeUndefined();
 expect(imageCorruptionSymptomV1("x")).toBeUndefined();
});

test("an intact image probes clean, a failing create or a failed check names its symptom",async()=>{
 expect(await probeImageIntegrityV1("rust",{createProbe:async()=>{}})).toBeUndefined();
 expect(await probeImageIntegrityV1("rust",{createProbe:async()=>{throw failure("EILSEQ");}})).toBe("EILSEQ");
 expect(await probeImageIntegrityV1("rust",{createProbe:async()=>{},check:async()=>"damaged"})).toBe("fsck");
 expect(await probeImageIntegrityV1("rust",{createProbe:async()=>{},check:async()=>"unknown"})).toBeUndefined();
 expect(await probeImageIntegrityV1("rust",{createProbe:async()=>{throw failure("ENOSPC");}})).toBeUndefined();
});

test("a corrupt image is retired whole and the intact ones are left alone",async()=>{
 const retired:string[]=[],lines:string[]=[];
 const corrupt=await healCorruptImagesV1({ids:["rust","graph"],ports:{createProbe:async id=>{if(id==="rust")throw failure("EFAULT");}},retire:async id=>{retired.push(id);return{retired:true};},write:line=>{lines.push(line);}});
 expect(corrupt).toEqual(["rust"]);expect(retired).toEqual(["rust"]);
 expect(lines.join("\n")).toContain("EFAULT");expect(lines.at(-1)).toContain("born again");expect(lines.at(-1)).toContain("neu angelegt");
});

test("a retirement that cannot run now is a warning and never throws",async()=>{
 const lines:string[]=[];
 await healCorruptImagesV1({ids:["rust"],ports:{createProbe:async()=>{throw failure("EILSEQ");}},retire:async()=>{throw new Error("held");},write:line=>{lines.push(line);}});
 expect(lines.at(-1)).toContain("Warning:");expect(lines.at(-1)).toContain("held");
});
