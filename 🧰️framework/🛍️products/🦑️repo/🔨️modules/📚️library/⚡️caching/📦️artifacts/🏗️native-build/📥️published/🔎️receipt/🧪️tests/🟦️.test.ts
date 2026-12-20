import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {isPublishedCargoReceiptLocatorV1} from "../🟦️.ts";

test("published receipt locators agree with the independent schema validator",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 for(const row of cases){expect(validate(row.locator),row.locator).toBe(row.valid);expect(isPublishedCargoReceiptLocatorV1(row.locator),row.locator).toBe(row.valid);}
});

test("receipt directory requires physical ancestry and refuses a replaced link",async()=>{
 const fs=await import("node:fs/promises"),path=await import("node:path"),os=await import("node:os");
 const {requirePublishedReceiptDirectoryV1}=await import("../🟦️.ts"),root=await fs.mkdtemp(path.join(os.tmpdir(),"semio-receipt-")),parts=["published","0123456789abcdef0123","prototype"] as const,directory=path.join(root,...parts);
 try{await fs.mkdir(directory,{recursive:true});expect(await requirePublishedReceiptDirectoryV1(root,parts)).toBe(directory);await fs.rename(directory,directory+"-other");await fs.symlink(directory+"-other",directory,process.platform==="win32"?"junction":"dir");await expect(requirePublishedReceiptDirectoryV1(root,parts)).rejects.toThrow();}finally{await fs.rm(root,{recursive:true,force:true});}
});

test("a fabricated storage reservation cannot invoke the visitor",async()=>{
 const {withAdmittedCargoStoreReceiptPathV1}=await import("../🟦️.ts"),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}},storage={} as Parameters<typeof withAdmittedCargoStoreReceiptPathV1>[0];let visited=false;
 await expect(withAdmittedCargoStoreReceiptPathV1(storage,"published/0123456789abcdef0123/prototype",async()=>{visited=true;},control,control)).rejects.toThrow("Original issued native storage reservation required");expect(visited).toBe(false);
});
