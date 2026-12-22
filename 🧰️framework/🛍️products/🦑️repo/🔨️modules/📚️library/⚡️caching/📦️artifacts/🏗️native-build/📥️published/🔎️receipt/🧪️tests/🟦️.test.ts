import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import custody from "./custody.json" with {type:"json"};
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

test("the admitted reader lends the directory only while lease, backing and physical ancestry hold",async()=>{
 const {mkdir,mkdtemp,realpath,rename,rm,symlink,lstat}=await import("node:fs/promises"),{tmpdir}=await import("node:os"),{join,resolve}=await import("node:path"),ts=(await import("typescript")).default,{requirePublishedReceiptDirectoryV1,isPublishedCargoReceiptLocatorV1}=await import("../🟦️.ts");
 const source=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text(),node=ts.createSourceFile("receipt.ts",source,ts.ScriptTarget.Latest,true).statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="withAdmittedCargoStoreReceiptPathV1")!,code=ts.transpileModule(node.getText(node.getSourceFile()).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const locator="published/0123456789abcdef0123/prototype";
 for(const row of custody){
  if(row.during==="link"&&process.platform==="win32")continue;
  const root=await realpath(await mkdtemp(join(tmpdir(),"receipt-custody-"))),directory=join(root,...locator.split("/")),events:string[]=[];let lost=false,held=false,visits=0;
  try{
   await mkdir(row.during==="link"?join(root,"elsewhere"):directory,{recursive:true});
   if(row.during==="link"){await mkdir(join(directory,".."),{recursive:true});await symlink(join(root,"elsewhere"),directory);}
   const ports={isPublishedCargoReceiptLocatorV1,requirePublishedReceiptDirectoryV1,join,resolve,lstat,requireNativeStorageReservationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},checkResourceLeaseControl:()=>{},readNativeStorageReservationPolicyV1:()=>({root,leaseDirectory:join(root,"leases")}),requireNativeStoragePathV1:(_base:string,path:string)=>path,withNativeStorageReservationOperationV1:async(_storage:unknown,_control:unknown,run:()=>Promise<unknown>)=>run(),withResourceLeases:async(options:{resources:{resource:string;mode:string}[]},run:()=>Promise<unknown>)=>{expect(options.resources).toEqual([{resource:"artifact:"+directory,mode:"shared"}]);held=true;try{return await run();}finally{held=false;}}};
   const admitted=new Function(...Object.keys(ports),code+"return withAdmittedCargoStoreReceiptPathV1;")(...Object.values(ports)) as typeof import("../🟦️.ts").withAdmittedCargoStoreReceiptPathV1;
   const storage={backing:{root},allocation:{kind:"compiler-workspace"},recheck:async()=>{events.push("recheck");if(lost)throw Error("backing lost");}} as unknown as Parameters<typeof admitted>[0],control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};
   const outcome=admitted(storage,locator,async path=>{visits++;expect(held).toBe(true);expect(path).toBe(directory);events.push("visit");if(row.during==="replace"){await rename(directory,directory+".retired");await mkdir(directory);}if(row.during.startsWith("lose"))lost=true;if(row.during.endsWith("throw"))throw Error("observation failed");return "observed";},control,control);
   if(row.failure===null){expect(await outcome,row.name).toBe("observed");expect(events).toEqual(["recheck","visit","recheck"]);}else await expect(outcome,row.name).rejects.toThrow(row.failure);
   expect(visits,row.name).toBe(row.visits);expect(held).toBe(false);
  }finally{await rm(root,{recursive:true,force:true});}
 }
});
