/** 🧪️ Law: a removal stopped after any single unlink leaves a directory the next open finishes: no image bytes stay once the first unlink happened, the image is born anew, nothing of the stopped one is adopted and nothing of it is left. */
import {expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmdirSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import {detachTestMountV1} from "../../../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import {hermeticScratchRootV1} from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {declareBuildTestEnvelopeV1,registerIsolatedBuildTestV1,withBuildTestInvocationV1} from "../../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {openNativePlatformStorageV1} from "../../../🌐️platform/🟦️.ts";
import {invalidateNativeImageRosterV1} from "../../../🍎️image/📡️roster/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./removal-stop.json" with {type:"json"};

declareBuildTestEnvelopeV1({owner:"test:native-removal-stop",maximumElapsedMilliseconds:420000,capabilities:{artifacts:true}});

const path=join(import.meta.dir,"../🟦️.ts"),source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
const declared=(name:string):ts.FunctionDeclaration=>source.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text===name)!;
const retirementBody=():string=>{let found="";const visit=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.expression.getText(source)==="parent"&&node.elseStatement&&node.elseStatement.getText(source).includes("unlinkSync"))found=node.elseStatement.getText(source);ts.forEachChild(node,visit);};visit(declared("retirePersistentNativeFundedChildV1"));return found;};
const compile=(code:string,ports:Record<string,unknown>):any=>new Function(...Object.keys(ports),ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replace(/^export /mu,""))(...Object.values(ports));

if(process.platform==="darwin")for(const row of cases)registerIsolatedBuildTestV1(import.meta.path,`${row.operation} stopped after unlink ${row.stopAfter} is born anew`,{bodyMilliseconds:90000,scope:{kind:"body"}},checkpoint=>withBuildTestInvocationV1(async original=>{
 expect(new Ajv({strict:true}).validate(schema.definitions.RemovalStopCase,row)).toBe(true);
 const scratch=realpathSync(mkdtempSync(join(hermeticScratchRootV1("native-build")!,"rs-"))),directory=join(scratch,"i"),leaseDirectory=join(scratch,"l"),root=join(directory,"m"),image=join(directory,"fixed.dmg"),receipt=join(directory,"image.json"),stage=join(directory,"stage.json"),custody=join(directory,"custody.json");
 try{
  mkdirSync(leaseDirectory);
  const options={directory,leaseDirectory,filesystemBytes:33554432,maximumPhysicalBytes:34603008,control:createIssuedResourceControlV1(original,"cache:removal-stop",80000)};
  const former=await openNativePlatformStorageV1(options);
  try{writeFileSync(join(root,"former"),"stopped");}finally{await former.close();}
  expect(detachTestMountV1(root).status).toBe(0);invalidateNativeImageRosterV1();
  for(const file of [stage,...(row.operation==="retire"?[custody]:[])])writeFileSync(file,"stopped");
  const stopped=Object.freeze(Error("stopped"));let unlinks=0;
  const ports={join,existsSync,rmdirSync,unlinkSync:(target:string)=>{unlinkSync(target);if(++unlinks===row.stopAfter)throw stopped;},requireNativeStorageRootCapabilityV1:()=>{},requireArtifactDescriptorClosureV1:()=>{},exact:()=>{},requireEmptyNativeImageMountDirectoryV1:()=>{},requireNativeFundedStageReceiptUnchangedV1:()=>{},requireNativeImageCustodyRecordUnchangedV1:()=>{},syncNativeSiblingParentDirectoryV1:async()=>{},action:()=>"remove-created",acceptedOwners:new Set()};
  const staged={path:stage,filename:"stage.json"},run=async():Promise<void>=>{
   if(row.operation==="retire")return compile("return async()=>"+retirementBody(),{...ports,check:()=>{},staged,custodyRecord:{path:custody},receipt,directory,image:{image,root},facts:{directory:{}},scope:{}})();
   const scope={directory,root,image,mountDirectory:{},backing:{},staged,pending:new Set(),outstanding:false,created:new Map([[directory,{}],[root,{}],[receipt,{}]])};
   compile(declared("removeSettledNativeImageV1").getText(source)+"\nreturn removeSettledNativeImageV1;",{...ports,scopeOf:()=>scope,check:()=>{},names:(folder:string)=>readdirSync(folder)})({});
  };
  await expect(run()).rejects.toBe(stopped);
  expect(readdirSync(directory).sort()).toEqual(row.left);
  expect(existsSync(image)).toBe(false);
  const born=await openNativePlatformStorageV1(options);
  try{
   const found=readdirSync(directory).sort(),oracle=new Database(":memory:");
   try{expect(oracle.query<{same:number},[string]>("select (select json_group_array(value) from (select value from json_each(?1) order by value))=json_array('fixed.dmg','image.json','m') as same").get(JSON.stringify(found))?.same).toBe(1);}finally{oracle.close();}
   expect(existsSync(join(root,"former"))).toBe(false);
   expect(statSync(root).dev).not.toBe(statSync(image).dev);
   expect(readdirSync(scratch).sort()).toEqual(["i","l"]);
  }finally{await born.close();}
  checkpoint();
 }finally{
  if(existsSync(root)&&statSync(root).dev!==statSync(directory).dev)expect(detachTestMountV1(root).status).toBe(0);
  rmSync(scratch,{recursive:true,force:true});
 }
}));
