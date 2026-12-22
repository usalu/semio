import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./funded-retirement.json";
import {requirePersistentNativeFundedRetirementCompletionV1} from "./🟦️.ts";

test.each(cases)("$case", async row => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="retirePersistentNativeFundedChildV1");if(!owner)throw Error("Recovered retirement owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return retirePersistentNativeFundedChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const image={image:"/child/fixed.dmg",root:"/child/m",port:{},maximumPhysicalBytes:100},parentImage={root:"/parent"},request={directory:"/child"},custody={kind:"kernel-ex",control:{}},cleanup={},enrollment={};
 const facts={backing:{dev:1,ino:2,size:3},root:{dev:1},directory:{},device:"disk"},fixed={parent:parentImage,retirement:{cleanup,request:row.failure==="request"?{}:request,enrollment}},receiver={image,...row.parent==="fixed"?{fixedRecovered:fixed}:{parent:{receiver:{image:parentImage},facts}},facts,options:{leaseDirectory:"/lease"}},events:string[]=[];let mappingWriters=0;
 const staged={path:"/child/stage.json",filename:"stage.json",publication:{}};let validations=0,custodyValidations=0;const custodyRecord={path:"/child/custody.json",filename:"custody.json",stamp:"same"};
 const ports={persistentMaintenanceParents:new Map([[custody,{live:true,receiver,port:image.port}]]),requireNativeStorageChildCleanupV1:()=>{},recheckFixedRecoveredScopeV1:async()=>{if(row.failure==="recheck")throw Error("changed original child");},acquireNativeStorageMappingWriterV1:async()=>{mappingWriters++;return{};},releaseNativeStorageMappingWriterV1:async()=>{},requirePersistentNativeRecoveredClaimV1:()=>{},join:(...parts:string[])=>parts.join("/"),readNativeImageRetirementFileV1:()=>({stamp:"same",bytes:Buffer.from("{}")}),readPublishedNativeFundedStageReceiptV1:()=>row.staged?staged:undefined,withNativeStorageChildCleanupAllocationV1:(_a:unknown,_b:unknown,_c:unknown,_d:unknown,verify:Function)=>verify({}),requirePublishedNativeFundedStageAllocationV1:()=>{if(row.failure==="allocation")throw Error("allocation mismatch");},requireNativeFundedStageReceiptUnchangedV1:()=>{validations++;if(row.failure==="changed"&&validations===3)throw Error("changed evidence");},names:(_path:string,maximum:number)=>{const all=["fixed.dmg","image.json","m",...row.staged?["stage.json"]:[],...row.custody?["custody.json"]:[],...row.failure==="roster"?["foreign"]:[]];if(all.length>maximum)throw Error("Unknown entry exceeds exact Native creator inventory");return all;},loadFundedRetirementV1:async()=>{},readNativeImageCustodyRecordV1:()=>row.custody?custodyRecord:undefined,requireNativeImageCustodyRecordUnchangedV1:()=>{custodyValidations++;if(row.failure==="custody"&&custodyValidations===3)throw Error("changed custody");},lstatSync:()=>({dev:1}),requireNativeImageAncestryBindingV1:()=>{},readNativeImageAncestryV1:()=>({}),bindPublishedNativeImageMountDirectoryV1:()=>({}),inspectPersistentReceiver:async()=>"mounted",nativeSuccessfulChildJournalV1:()=>{},existsSync:()=>false,imageSchema:{definitions:{ImageProtocol:{const:{journalMaximumBytes:100}}}},nativeCreatorClaimAbsentV1:async()=>true,requireNativeSuccessfulChildReadersV1:async()=>{},requireNativeInactiveCapsuleReadersV1:async(directory:string,entries:{name:string,type:string}[])=>{expect(directory).toBe("/child");expect(entries).toEqual([{name:"fixed.dmg",type:"REG"},{name:"image.json",type:"REG"},{name:"m",type:"DIR"},...row.staged?[{name:"stage.json",type:"REG"}]:[],...row.custody?[{name:"custody.json",type:"REG"}]:[]]);if(row.failure==="descriptor")throw Error("open staged receipt");},requireArtifactDescriptorClosureV1:()=>{},detachOwnedImage:async()=>{events.push("detach");},dirname:()=>"/",invalidateNativeImageRosterV1:()=>{},observeNativeImageInventoryV1:async()=>{},captureOwnedCommandV1:()=>{},nativeImageHdiutilProgramV1:"",limits:{maximumOutputBytes:1,maximumOutputLines:1},inventoryPolicy:()=>({}),exact:()=>{},requireEmptyNativeImageMountDirectoryV1:()=>{},unlinkSync:(p:string)=>events.push("unlink:"+p),rmdirSync:(p:string)=>events.push("rmdir:"+p),syncNativeSiblingParentDirectoryV1:async()=>{}};
 const completions=new Map<object,unknown>(),intent={},loan={};
 const fundedPorts={
  persistentFundedRetirementCompletions:completions,
  readNativeStorageChildRetirementAllocationV1:(...input:unknown[])=>{expect(input).toEqual([cleanup,enrollment,request,parentImage,custody.control]);return {};},
  withNativeStorageMappingReadV1:async(binding:{root:string},body:(control:object)=>Promise<unknown>,writer:object)=>{
   expect(binding.root).toBe(parentImage.root);expect(writer).toBeDefined();return body(custody.control);
  },
  requireNativeStorageMappingReadV1:(binding:{root:string;control:object})=>{
   expect(binding).toMatchObject({root:parentImage.root,control:custody.control});
  },
  preparePersistentFundedRetirementV1:async(parent:object,observed:object,guard:object,owner:object,held:object,selected:object,claim:unknown,stage:unknown,receipt:{stamp:string},verify:()=>void)=>{
   expect([parent,observed,guard,owner,held,selected,claim,stage,receipt.stamp]).toEqual([parentImage,receiver,custody,cleanup,enrollment,request,undefined,row.staged?staged:undefined,"same"]);
   verify();events.push("funded-prepared");return {intent,loan};
  }
 };
 const bindings={...ports,...fundedPorts},run=new Function(...Object.keys(bindings),js)(...Object.values(bindings));using db=new Database(":memory:");
 const expected=db.query("select case when ?1 in ('allocation','roster','request','recheck') then 'refused-before-detach' when ?1 in ('changed','descriptor','custody') then 'refused-before-removal' when ?2 = 'fixed' then 'removed' else 'prepared' end outcome").get(row.failure,row.parent??"persistent") as {outcome:string};expect(expected.outcome).toBe(row.outcome);
 if(row.outcome==="prepared"){
  const token=await run(image,custody,cleanup,enrollment,request);
  expect(completions.get(token)).toMatchObject({parent:parentImage,cleanup,enrollment,request,custody,intent,loan});
 }else if(row.outcome==="removed")await run(image,custody,cleanup,enrollment,request);
 else await expect(run(image,custody,cleanup,enrollment,request)).rejects.toThrow();
 expect(events.includes("detach")).toBe(row.outcome!=="refused-before-detach");
 expect(events.includes("funded-prepared")).toBe(row.outcome==="prepared");
 expect(events.some(event=>event.startsWith("unlink:"))).toBe(row.outcome==="removed");
 if(row.outcome==="removed"){expect(events.includes("unlink:/child/stage.json")).toBe(row.staged);expect(events.includes("unlink:/child/custody.json")).toBe(row.custody===true);const at=(path:string)=>events.indexOf("unlink:"+path);if(row.custody){expect(at("/child/image.json")).toBeLessThan(at("/child/custody.json"));expect(at("/child/custody.json")).toBeLessThan(at("/child/fixed.dmg"));}}
 if(row.parent==="fixed")expect(mappingWriters).toBe(0);
});

test("retained completion requires an issued authority", async()=>{
 const unissued={} as never;
 await expect(requirePersistentNativeFundedRetirementCompletionV1(unissued,unissued,unissued,unissued)).rejects.toThrow("Exact funded retirement completion required");
});

test("funded retirement loader resolves and binds its sealed literal authority",async()=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="loadFundedRetirementV1");if(!owner)throw Error("Funded retirement loader missing");
 const names=["fundedRetirementProtocolV1","requirePersistentFundedRetirementSettledV1","capturePersistentFundedRetirementRosterV1","classifyPersistentFundedRetirementRosterV1","requirePersistentFundedRetirementProjectedPathsV1","readFundedRetirementIntentV1","publishFundedRetirementIntentV1","markFundedRetirementIntentAbsentV1","finishFundedRetirementIntentV1","readNativeStorageChildRetirementAllocationV1","requireNativeStorageSettledChildRetirementV1","captureRecoveredNativeCreatorClaimWitnessV1","verifyRecoveredNativeCreatorClaimWitnessV1"];
 const imports:string[]=[];const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword){expect(node.arguments.length===1||node.arguments.length===2).toBe(true);expect(ts.isStringLiteral(node.arguments[0]!)).toBe(true);if(node.arguments.length===2){expect((node.arguments[0] as ts.StringLiteral).text.endsWith(".json")).toBe(true);expect(node.arguments[1]!.getText(source).replace(/\s/gu,"")).toBe('{with:{type:"json"}}');}imports.push((node.arguments[0] as ts.StringLiteral).text);}ts.forEachChild(node,visit);};visit(owner);
 using db=new Database(":memory:");expect((db.query("select count(distinct value) n from json_each(?)").get(JSON.stringify(imports)) as {n:number}).n).toBe(5);
 const absolute=owner.getText(source).replace(/import\("([^"]+)"(?=,|\))/gu,(_match,path:string)=>`import(${JSON.stringify(new URL(path,import.meta.url).href)}`);
 const js=ts.transpileModule(`let fundedRetirementLoadingV1,${names.join(",")};${absolute};return async()=>{await loadFundedRetirementV1();return {${names.join(",")}};}`,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const bound=await new Function(js)()();const retirement=await import("./🪦️funded-retirement/🟦️.ts"),intent=await import("./🪦️funded-retirement/📓️intent/🟦️.ts"),storage=await import("../../🟦️.ts"),claim=await import("../../🌱️birth/🧾️claim/🟦️.ts"),schema=await import("./🪦️funded-retirement/🔣️schema.json");
 expect(bound.fundedRetirementProtocolV1).toEqual(schema.default.definitions.Protocol.const);
 for(const name of names.slice(1))expect(bound[name]).toBe((retirement as any)[name]??(intent as any)[name]??(storage as any)[name]??(claim as any)[name]);
});
