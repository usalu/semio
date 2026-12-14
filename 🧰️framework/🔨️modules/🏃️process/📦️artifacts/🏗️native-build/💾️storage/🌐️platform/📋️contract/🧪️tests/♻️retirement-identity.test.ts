import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../../../🧬️schema/🔣️.json";
import cases from "./♻️retirement-identity.json";
import {readNativeImageRetirementRequestV1} from "../🟦️.ts";
import {nativeImageRetirementExpectationV1} from "../../../🧹️whole/🟦️.ts";
import {captureNativeImageRetirementExpectationV1} from "../../../🧱️fixed/🟦️.ts";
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
 for(const [relative,name] of [["../../../🧱️fixed/🟦️.ts","retireNativeFixedPlatformV1"],["../../../🍎️image/🟦️.ts","retireNativeImageStorageV1"]]){
  const tree=ts.createSourceFile("retirement.ts",readFileSync(new URL(relative!,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text===name)!;
  const code=ts.transpileModule(fn.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return "+name;
  const initial=nativeImageRetirementExpectationV1("a".repeat(64),{dev:1n,ino:77405618595605940n,size:206n});let current=initial.ino,released=false,removed=false;
  const noop=()=>{},ports={requireNativeStorageRootCapabilityV1:noop,requireNativeImageEnvelopeV1:noop,requireArtifactDescriptorClosureV1:noop,fixedPlatformV1:()=>({filename:"fixed.dir"}),readNativeImageRetirementRequestV1,checkResourceLeaseControl:noop,process:{platform:"darwin"},requireMaterializedPathV1:(value:string)=>value,join:(...parts:string[])=>parts.join("/"),nativeImageRootV1:(value:string)=>value+"/m",requireNativeImagePublicationSettledV1:noop,requireNativeImageUnlinkedV1:noop,captureNativeImageRetirementExpectationV1:()=>initial,acquireQueuedResourceLease:async()=>{current="77405618595605941";return{release(){released=true;}};},randomBytes:()=>({toString:()=>"owner"}),requireNativeImageRetirementExpectationV1:(_image:string,_receipt:string,expected:typeof initial)=>{if(expected.ino!==current)throw Error("Expected original image retirement identity changed");},rmSync:()=>{removed=true;}};
  const retire=new Function(...Object.keys(ports),code)(...Object.values(ports));
  await expect(retire({directory:"image",leaseDirectory:"leases",control:{},filesystemBytes:1,maximumPhysicalBytes:1},{version:1,wait:true})).rejects.toThrow("Expected original image retirement identity changed");expect(released).toBe(true);expect(removed).toBe(false);
 }
});
