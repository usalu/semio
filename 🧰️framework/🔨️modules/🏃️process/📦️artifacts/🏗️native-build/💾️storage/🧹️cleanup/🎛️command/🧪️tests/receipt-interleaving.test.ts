/** 🧪️ Law: a staged receipt rewritten between two steps refuses before the first removal or not at all, so no removal stops half way, and a receipt rewritten while the image receipt is flushed is never published as ready. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {closeSync,constants,existsSync,fstatSync,fsyncSync,mkdirSync,mkdtempSync,openSync,readdirSync,readFileSync,rmdirSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import ts from "typescript";
import {readNativeImageRetirementFileV1} from "../../../📄️retirement-file/🟦️.ts";
import {requireNativeFundedStageReceiptUnchangedV1} from "../🧾️funded-receipt/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./receipt-interleaving.json" with {type:"json"};

const path=join(import.meta.dir,"../🟦️.ts"),source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
const declared=(name:string):ts.FunctionDeclaration=>source.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text===name)!;
const retirementBody=():string=>{let found="";const visit=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(source)==="parent"&&node.elseStatement&&node.elseStatement.getText(source).includes("unlinkSync"))found=node.elseStatement.getText(source);ts.forEachChild(node,visit);};visit(declared("retirePersistentNativeFundedChildV1"));return found;};
const compile=(code:string,ports:Record<string,unknown>):any=>new Function(...Object.keys(ports),ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replace(/^export /mu,""))(...Object.values(ports));

test.each(cases)("$name",async row=>{
 expect(new Ajv({strict:true}).validate(schema.definitions.ReceiptInterleavingCase,row)).toBe(true);
 const directory=mkdtempSync(join(tmpdir(),"receipt-interleaving-")),image=join(directory,"fixed.dmg"),root=join(directory,"m"),receipt=join(directory,"image.json"),stage=join(directory,"stage.json");
 try{
  writeFileSync(image,"image");writeFileSync(stage,"stage");
  const staged={path:stage,filename:"stage.json",stamp:readNativeImageRetirementFileV1(stage,64).stamp,publication:{receiptSha256:createHash("sha256").update("stage").digest("hex")}};
  if(row.operation!=="publish"){writeFileSync(receipt,"{}");mkdirSync(root);}
  let interleaved=false,checks=0;
  const interleave=(step:string):void=>{if(!interleaved&&row.interleave===step){interleaved=true;writeFileSync(stage,"other");}};
  const ports={join,existsSync,constants,openSync,closeSync,fstatSync,writeFileSync,rmdirSync,Buffer,requireNativeFundedStageReceiptUnchangedV1,readNativeImageRetirementFileV1,
   fsyncSync:(descriptor:number)=>{fsyncSync(descriptor);interleave("flush");},
   unlinkSync:(target:string)=>{unlinkSync(target);interleave("first-unlink");},
   requireArtifactDescriptorClosureV1:()=>{},requireNativeStorageRootCapabilityV1:()=>{},exact:()=>{},requireEmptyNativeImageMountDirectoryV1:()=>{},requireNativeImageCustodyRecordUnchangedV1:()=>{},syncNativeSiblingParentDirectoryV1:async()=>{},nativeBootSessionV1:()=>"boot",readNativeImageAncestryV1:()=>[],stampFrom:()=>"stamp",receiverSchema:{definitions:{Protocol:{const:{maximumReceiptBytes:4096}}}},action:()=>"remove-created",acceptedOwners:new Set()};
  const run=async():Promise<void>=>{
   if(row.operation==="publish"){const scope={options:{filesystemBytes:1,maximumPhysicalBytes:1},directory,backing:{dev:1,ino:1,size:5},mountDirectory:{},staged,created:new Map([[directory,{}]])};const current=fstatSync(openSync(directory,constants.O_RDONLY));scope.created.set(directory,{dev:current.dev,ino:current.ino});compile(declared("writePersistentReceipt").getText(source)+"\nreturn writePersistentReceipt;",{...ports,check:()=>{}})(scope);return;}
   if(row.operation==="remove"){const scope={directory,root,image,mountDirectory:{},backing:{},staged,pending:new Set(),outstanding:false,created:new Map([[directory,{}],[root,{}],[receipt,{}]])};compile(declared("removeSettledNativeImageV1").getText(source)+"\nreturn removeSettledNativeImageV1;",{...ports,scopeOf:()=>scope,check:()=>{},names:(folder:string)=>{const found=readdirSync(folder);interleave("inventory");return found;}})({});return;}
   await compile("return async()=>"+retirementBody(),{...ports,check:()=>{if(!checks++)interleave("first-check");},staged,custodyRecord:undefined,receipt,directory,image:{image,root},facts:{directory:{}},scope:{}})();
  };
  let refused=false;try{await run();}catch(error){refused=true;expect(String(error)).toMatch(/staged receipt/u);}
  const remaining=existsSync(directory)?readdirSync(directory).sort():[],oracle=new Database(":memory:");
  try{
   expect(interleaved).toBe(true);expect(refused).toBe(row.refused);expect(remaining).toEqual(row.remaining);
   expect(oracle.query<{same:number},[string,string]>("select (select json_group_array(value) from (select value from json_each(?1) order by value))=(select json_group_array(value) from (select value from json_each(?2) order by value)) as same").get(JSON.stringify(remaining),JSON.stringify(row.remaining))?.same).toBe(1);
  }finally{oracle.close();}
 }finally{rmSync(directory,{recursive:true,force:true});}
});
