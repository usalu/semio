import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import formats from "./♻️retirement-format.json" with {type:"json"};
import schema from "../../../🧬️schema/🔣️.json";
import cases from "./♻️retirement-identity.json";
import {readNativeImageRetirementRequestV1} from "../🟦️.ts";
import {nativeImageRetirementExpectationV1} from "../../../🧹️whole/🟦️.ts";
import {captureNativeImageRetirementExpectationV1,requireNativeImageRetirementExpectationV1} from "../../../🧱️fixed/🟦️.ts";
import {testScratchRootV1} from "../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {readFileSync,lstatSync} from "node:fs";
import {fileURLToPath} from "node:url";
import ts from "typescript";

test("retirement preserves exact Windows-scale physical identity",()=>{
 const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ImageRetirementRequest"});
 for(const row of cases){const request={version:1,wait:false,expectedImage:{receiptSha256:"a".repeat(64),dev:row.dev,ino:row.ino,size:4096,allocatedBytes:4096}};expect(validate(request)).toBe(row.accepted);if(row.accepted)expect(readNativeImageRetirementRequestV1(request).expectedImage as unknown).toEqual(request.expectedImage);else expect(()=>readNativeImageRetirementRequestV1(request)).toThrow();}
});

test("capture distinguishes adjacent inodes above the safe integer range",()=>{
 const first=nativeImageRetirementExpectationV1("a".repeat(64),{dev:4130025757n,ino:77405618595605940n,size:206n});
 const second=nativeImageRetirementExpectationV1("a".repeat(64),{dev:4130025757n,ino:77405618595605941n,size:206n});
 expect(first.ino).toBe("77405618595605940");expect(second.ino).toBe("77405618595605941");expect(first.ino).not.toBe(second.ino);
 expect(readNativeImageRetirementRequestV1({version:1,wait:false,expectedImage:first}).expectedImage).toEqual(first);
});

test("ordinary retirement captures an exact current backing and receipt",()=>{
 const image=new URL("./♻️retirement-identity.json",import.meta.url),receipt=image,stat=lstatSync(image,{bigint:true});
 const captured=captureNativeImageRetirementExpectationV1(fileURLToPath(image),fileURLToPath(receipt));
 expect(captured.ino).toBe(String(stat.ino));expect(captured.dev).toBe(String(stat.dev));expect(captured.size).toBe(Number(stat.size));
 expect(captured.receiptSha256).toBe(createHash("sha256").update(readFileSync(receipt)).digest("hex"));
});

test("ordinary retirement refuses a backing replaced while awaiting custody",async()=>{
 for(const [relative,name] of [["../../../🧱️fixed/🟦️.ts","retireNativeFixedPlatformV1"]]){
  const tree=ts.createSourceFile("retirement.ts",readFileSync(new URL(relative!,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text===name)!;
  const code=ts.transpileModule(fn.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return "+name;
  const initial=nativeImageRetirementExpectationV1("a".repeat(64),{dev:1n,ino:77405618595605940n,size:206n});let current=initial.ino,released=false,removed=false;
  const noop=()=>{},ports={requireNativeStorageRootCapabilityV1:noop,requireNativeImageEnvelopeV1:noop,requireArtifactDescriptorClosureV1:noop,fixedPlatformV1:()=>({filename:"fixed.dir"}),readNativeImageRetirementRequestV1,checkResourceLeaseControl:noop,process:{platform:"darwin"},requireMaterializedPathV1:(value:string)=>value,join:(...parts:string[])=>parts.join("/"),nativeImageRootV1:(value:string)=>value+"/m",requireNativeImagePublicationSettledV1:noop,requireNativeImageUnlinkedV1:noop,captureNativeImageRetirementExpectationV1:()=>initial,acquireQueuedResourceLease:async()=>{current="77405618595605941";return{release(){released=true;}};},randomBytes:()=>({toString:()=>"owner"}),requireNativeImageRetirementExpectationV1:(_image:string,_receipt:string,expected:typeof initial)=>{if(expected.ino!==current)throw Error("Expected original image retirement identity changed");},rmSync:()=>{removed=true;}};
  const retire=new Function(...Object.keys(ports),code)(...Object.values(ports));
  await expect(retire({directory:"image",leaseDirectory:"leases",control:{},filesystemBytes:1,maximumPhysicalBytes:1},{version:1,wait:true})).rejects.toThrow("Expected original image retirement identity changed");expect(released).toBe(true);expect(removed).toBe(false);
 }
});


test("ASIF retirement proves its descriptor magic, blocks and receipt without accepting raw size",()=>{
 const base=testScratchRootV1("retirement-asif");mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"asif-")),image=join(root,"image"),receipt=join(root,"receipt"),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};
 try{writeFileSync(image,Buffer.from("shdw payload"));writeFileSync(receipt,"receipt");const expected=captureNativeImageRetirementExpectationV1(image,receipt);expect(expected.format).toBe("asif");expect(expected.size).toBeUndefined();requireNativeImageRetirementExpectationV1(image,receipt,expected,control);expect(()=>requireNativeImageRetirementExpectationV1(image,receipt,{...expected,allocatedBytes:expected.allocatedBytes+512},control)).toThrow("identity changed");writeFileSync(image,Buffer.from("raw! payload"));expect(()=>requireNativeImageRetirementExpectationV1(image,receipt,expected,control)).toThrow("identity changed");}finally{rmSync(root,{recursive:true,force:true});}
});


test("closed raw and ASIF expectations agree with Ajv and SQLite",()=>{
 const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ImageRetirementRequest"}),db=new Database(":memory:");try{for(const row of formats){const request={version:1,wait:false,expectedImage:{receiptSha256:"a".repeat(64),dev:"1",ino:"2",allocatedBytes:2048,...row.shape}},text=JSON.stringify(row.shape),oracle=db.query("select coalesce((json_type(?1, char(36,46,115,105,122,101)) is not null and json_type(?1, char(36,46,102,111,114,109,97,116)) is null) or (json_type(?1, char(36,46,115,105,122,101)) is null and json_extract(?1, char(36,46,102,111,114,109,97,116)) = char(97,115,105,102)),0) as accepted").get(text) as {accepted:number|null};const valid=validate(request);expect(valid,row.id).toBe(row.accepted);expect(Boolean(oracle.accepted),row.id).toBe(row.accepted);if(valid)expect(readNativeImageRetirementRequestV1(request).expectedImage).toEqual(request.expectedImage);else expect(()=>readNativeImageRetirementRequestV1(request)).toThrow();}}finally{db.close();}
});
