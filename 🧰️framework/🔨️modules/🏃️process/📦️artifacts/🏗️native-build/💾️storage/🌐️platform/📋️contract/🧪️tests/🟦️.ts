import {hermeticScratchRootV1} from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {test,expect} from "bun:test";
import {withBuildTestInvocationV1} from "../../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {evaluateExtractedFunctionV1} from "../../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import schema from "../../../🧬️schema/🔣️.json";
import corpus from "./🔣️.json";
import {nativeImageLinkedV1,readNativeImageMaintenanceRequestV1,requireNativeImageUnlinkedV1,requireNativeStoragePathV1} from "../🟦️.ts";
import {spawnSync as shardSpawnV1} from "node:child_process";
import {mkdirSync as shardMkdirV1,mkdtempSync as shardMkdtempV1,realpathSync as shardRealpathV1,rmSync as shardRmV1,lstatSync as shardLstatV1} from "node:fs";
import {join as shardJoinV1} from "node:path";
import {testScratchRootV1 as shardScratchV1} from "../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import {appendNativeImageShardEventV1 as shardAppendV1} from "../../../🍎️image/🧩️shard/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../🔒️leases/🟦️.ts";
import {findWorkspaceRoot,type ScriptInvocation} from "../../../../../../🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

function maintenanceMethods(){const methods:ts.ArrowFunction[]=[];for(const path of["../../../🍎️image/🟦️.ts","../../../🧱️fixed/🟦️.ts","../../../🧹️cleanup/🎛️command/🟦️.ts"]){const file=ts.createSourceFile(path,readFileSync(new URL(path,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);const visit=(node:ts.Node)=>{if(ts.isPropertyAssignment(node)&&node.name.getText(file)==="withExclusiveMaintenance"&&ts.isArrowFunction(node.initializer))methods.push(node.initializer);ts.forEachChild(node,visit);};visit(file);}return methods;}

test("closed maintenance results agree with independent Ajv and SQLite lifetime outcomes",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.ImageMaintenanceResult),db=new Database(":memory:");
 try{for(const row of corpus.outcomes){const value:unknown=row.value,oracle=db.query("SELECT json_type(?1)='object' AND ((json_type(?1,'$.acquired')='false' AND (SELECT count(*) FROM json_each(?1))=1) OR (json_type(?1,'$.acquired')='true' AND (SELECT count(*) FROM json_each(?1))=2 AND EXISTS(SELECT 1 FROM json_each(?1) WHERE key='value'))) AS accepted").get(JSON.stringify(value)) as {accepted:number|null};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(validate(value)).toBe(row.accepted);expect(validateJsonSchemaSubset(schema.definitions.ImageMaintenanceResult,value,schema).length===0).toBe(row.accepted);}}
 finally{db.close();}
});

test("actual platform maintenance methods preserve original values and refuse cancellation across awaits",async()=>{
 const methods=maintenanceMethods(),db=new Database(":memory:");expect(methods.length).toBe(3);
 try{const image=methods[0]!;for(const row of corpus.callbacks){const abort=new AbortController(),failure=Error("original maintenance interruption"),value=Object.freeze({owner:Symbol("original")}),control={signal:abort.signal,remainingMilliseconds:()=>1000,publish:async()=>{},yieldContinuation:async()=>{}};let checks=0,calls=0;
  const recheck=async()=>{checks++;await Promise.resolve();if(checks===1&&row.interrupt==="precheck"||checks===2&&row.interrupt==="postcheck")abort.abort(failure);checkResourceLeaseControl(control);},
  bindings={withNativeImageBodyOperationV1:(_owner:unknown,operationControl:unknown,operation:(control:unknown)=>Promise<unknown>)=>operation(operationControl),actualOwner:Object.freeze({owner:Symbol("owner")}),bodyControl:control,proof:Object.freeze({fixtureOnly:true}),port:Object.freeze({owner:Symbol("port")}),recheck,readNativeImageMaintenanceRequestV1,checkResourceLeaseControl};
  const source=ts.transpileModule("const maintenance="+image.getText()+";",{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.None}}).outputText,run=evaluateExtractedFunctionV1(source,"maintenance",bindings) as (request:unknown,body:(port:unknown)=>Promise<unknown>)=>Promise<{acquired:boolean;value?:unknown}>;
  let caught=false,actual:unknown,result:{acquired:boolean;value?:unknown}|undefined;try{result=await run({version:1,wait:true},async port=>{calls++;expect(port).toBe(bindings.port);await Promise.resolve();if(row.interrupt==="body")abort.abort(failure);if(row.interrupt==="failure")throw failure;if(row.interrupt==="undefined")throw undefined;return value;});}catch(error){caught=true;actual=error;}
  const oracle=db.query("SELECT ?1='none' AS accepted").get(row.interrupt) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(caught).toBe(!row.accepted);if(row.accepted){expect(result?.acquired).toBe(true);expect(result?.value).toBe(value);expect(checks).toBe(2);}else expect(actual).toBe(row.interrupt==="undefined"?undefined:failure);expect(calls).toBe(row.interrupt==="precheck"?0:1);
 }for(const method of methods.slice(1)){const text=method.getText(),body=text.search(/await (?:body|run)\(port,custody\)/);expect(body).toBeGreaterThanOrEqual(0);expect(text.slice(body)).toMatch(/await (?:recheckPhysical|physical|strict)\(/);expect(text).toContain("captureResourceLeaseWriterProofV1(");expect(text).toContain("withNativeImageBorrowerOperationV1(");}}finally{db.close();}
});

test("actual maintenance methods retain exclusion through final backing recheck",()=>{
 const methods=maintenanceMethods();expect(methods.length).toBe(3);
 for(const method of methods){const text=method.getText(),body=text.search(/await (?:body|run)\(port,/),after=text.slice(body),recheck=after.search(/await (?:recheck|recheckPhysical|physical|strict)\(/);expect(body).toBeGreaterThanOrEqual(0);expect(recheck).toBeGreaterThanOrEqual(0);expect(after.indexOf("return{acquired:true")).toBeGreaterThan(recheck);expect(text).toContain('kind:"kernel-ex"');}
 for(const method of methods.slice(1)){const text=method.getText();expect(text).toContain("return{acquired:false as const}");expect(text).toContain("finally{held.live=false;}");expect(text).toContain("withNativeImageTerminalCloseV1(");}
});


test("maintenance disposition data agrees with independent validators and grants no writer proof",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.ImageMaintenanceCustody),db=new Database(":memory:");try{for(const row of corpus.custody){const encoded=JSON.stringify(row.value),oracle=db.query("SELECT (json_extract(?1,'$.kind')='kernel-ex' AND json_type(?1,'$.proof')='object' AND (SELECT count(*) FROM json_each(?1))=2 AND (SELECT count(*) FROM json_each(?1,'$.proof'))=0) OR (json_extract(?1,'$.kind')='fresh-private' AND (SELECT count(*) FROM json_each(?1))=1) AS accepted").get(encoded)as{accepted:number|null};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(Boolean(validate(row.value))).toBe(row.accepted);expect(validateJsonSchemaSubset(schema.definitions.ImageMaintenanceCustody,row.value,schema).length===0).toBe(row.accepted);}}finally{db.close();}
});


test("historical retirement request matches closed Ajv and SQLite images",async()=>{
 const {readNativeImageRetirementRequestV1}=await import("../🟦️.ts"),validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ImageRetirementRequest"}),db=new Database(":memory:");
 try{for(const row of corpus.retirement){const encoded=JSON.stringify(row.value),value=row.value as unknown,oracle=db.query("SELECT json_extract(?1,'$.version')=1 AND json_type(?1,'$.wait') IN ('true','false') AND (SELECT count(*) FROM json_each(?1))=CASE WHEN json_type(?1,'$.expectedImage') IS NULL THEN 2 ELSE 3 END AND (json_type(?1,'$.expectedImage') IS NULL OR (json_type(?1,'$.expectedImage')='object' AND (SELECT count(*) FROM json_each(?1,'$.expectedImage'))=5 AND length(json_extract(?1,'$.expectedImage.receiptSha256'))=64 AND json_extract(?1,'$.expectedImage.receiptSha256') NOT GLOB '*[^a-f0-9]*' AND NOT EXISTS(SELECT 1 FROM json_each(?1,'$.expectedImage') WHERE key IN ('size','allocatedBytes') AND (type!='integer' OR value<CASE WHEN key='size' THEN 1 ELSE 0 END OR value>9007199254740991)) AND json_type(?1,'$.expectedImage.dev')='text' AND json_type(?1,'$.expectedImage.ino')='text' AND length(json_extract(?1,'$.expectedImage.dev')) BETWEEN 1 AND 20 AND length(json_extract(?1,'$.expectedImage.ino')) BETWEEN 1 AND 20 AND json_extract(?1,'$.expectedImage.dev') NOT GLOB '*[^0-9]*' AND json_extract(?1,'$.expectedImage.ino') NOT GLOB '*[^0-9]*' AND (json_extract(?1,'$.expectedImage.dev')='0' OR substr(json_extract(?1,'$.expectedImage.dev'),1,1)!='0') AND (json_extract(?1,'$.expectedImage.ino')='0' OR substr(json_extract(?1,'$.expectedImage.ino'),1,1)!='0') AND json_type(?1,'$.expectedImage.size')='integer' AND json_type(?1,'$.expectedImage.allocatedBytes')='integer')) AS accepted").get(encoded) as {accepted:number|null};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(validate(value)).toBe(row.accepted);if(row.accepted)expect(readNativeImageRetirementRequestV1(value).version).toBe(1);else expect(()=>readNativeImageRetirementRequestV1(value)).toThrow();}}
 finally{db.close();}
 const image={receiptSha256:"a".repeat(64),dev:"1",ino:"2",size:4096,allocatedBytes:4096};let reads=0;const changing={version:1,wait:false,expectedImage:{...image,get size(){return ++reads===1?4096:"changed";}}};expect(()=>readNativeImageRetirementRequestV1(changing)).toThrow("Closed original image retirement request required");
});

test.skipIf(process.platform!=="darwin")("historical retirement binds queued exclusive acquisition to detached expected identity (macOS image backend)",async()=>{
 const {join}=await import("node:path"),fs=await import("node:fs"),crypto=await import("node:crypto"),root=findWorkspaceRoot(import.meta.dir),{scriptCompilerAdmissionControlV1}=await import("../../../../../../🏗️build/🎟️capacity/🟦️.ts"),leases=await import("../../../../../../🔒️leases/🟦️.ts"),{retireNativeImageStorageV1}=await import("../../../🍎️image/🟦️.ts");const {readNativeBootSessionV1,readNativeImageAncestryV1}=await import("../../🥾️boot/🟦️.ts");
 await withBuildTestInvocationV1(async(original:ScriptInvocation)=>{const control=scriptCompilerAdmissionControlV1(original,"test:historical-retirement",0),scope=fs.mkdtempSync(join(hermeticScratchRootV1("native-build")!,"ri-")),directory=join(scope,"i"),leaseDirectory=join(scope,"l"),image=join(directory,"fixed.dmg"),receipt=join(directory,"image.json"),resource="native-fixed-image:"+directory,options={directory,leaseDirectory,filesystemBytes:33554432,maximumPhysicalBytes:34603008,maximumLeaseDatabaseBytes:16384,control};let blocker:Awaited<ReturnType<typeof leases.acquireResourceLease>>|undefined,work:Promise<boolean>|undefined;
 const boot=await readNativeBootSessionV1(control,process.cwd()),create=(byte:number)=>{fs.mkdirSync(join(directory,"m"),{recursive:true});fs.writeFileSync(image,Buffer.alloc(4096,byte),{flag:"wx"});const row=fs.lstatSync(image),mount=fs.lstatSync(join(directory,"m"),{bigint:true});fs.writeFileSync(receipt,JSON.stringify({version:1,filesystemBytes:options.filesystemBytes,maximumPhysicalBytes:row.size,bootSession:boot,dev:row.dev,ino:row.ino,size:row.size,ancestry:readNativeImageAncestryV1(directory),mountDirectory:{dev:String(mount.dev),ino:String(mount.ino),mode:Number(mount.mode)}})+"\n",{flag:"wx"});return{receiptSha256:crypto.createHash("sha256").update(fs.readFileSync(receipt)).digest("hex"),dev:String(row.dev),ino:String(row.ino),size:row.size,allocatedBytes:row.blocks*512};};
 try{const first=create(1),request={version:1 as const,wait:true,expectedImage:{...first}};blocker=await leases.acquireResourceLease({directory:leaseDirectory,resource,mode:"exclusive",signal:control.signal,control,maximumDatabaseBytes:16384});let settled=false;work=retireNativeImageStorageV1(options,request);void work.then(()=>{settled=true;},()=>{settled=true;});await control.yieldContinuation();expect(settled).toBe(false);fs.renameSync(directory,join(scope,"old"));const replacement=create(2);Object.assign(request.expectedImage,replacement);blocker.release();blocker=undefined;await control.yieldContinuation();await expect(work).rejects.toThrow("Expected original image retirement identity changed");work=undefined;expect(String(fs.lstatSync(image).ino)).toBe(replacement.ino);expect(fs.readFileSync(image)[0]).toBe(2);expect(fs.existsSync(join(scope,"old/fixed.dmg"))).toBe(true);
 for(const field of["dev","ino","size","allocatedBytes"] as const){await expect(retireNativeImageStorageV1(options,{version:1,wait:false,expectedImage:{...replacement,[field]:field==="dev"||field==="ino"?String(BigInt(replacement[field])+1n):Number(replacement[field])+1}})).rejects.toThrow("Expected original image retirement identity changed");expect(fs.readFileSync(image)[0]).toBe(2);}
 const exact={version:1 as const,wait:false,expectedImage:replacement};expect(await retireNativeImageStorageV1(options,exact)).toBe(true);expect(fs.existsSync(directory)).toBe(false);
 }finally{blocker?.release();if(work)await Promise.allSettled([work]);fs.rmSync(scope,{recursive:true,force:true});}
 });
},30000);

test.skipIf(process.platform!=="darwin")("a storage path may hand over to another image only at the mount point of a live shard of its partition, equal to the kernel device table",()=>{
 const shell=(program:string,args:readonly string[])=>{const row=shardSpawnV1(program,[...args],{encoding:"utf8",env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"}});if(row.status!==0)throw Error(program+" "+args.join(" ")+": "+row.stderr+row.stdout);return row.stdout;};
 const directory=shardRealpathV1(shardMkdtempV1(shardJoinV1(shardScratchV1("shard"),"cross-"))),root=shardJoinV1(directory,"m"),mount=shardJoinV1(root,"u","w"),made:string[]=[];
 const attach=(image:string,point:string,size:string)=>{const seed=shardJoinV1(directory,"seed-"+made.length);shardMkdirV1(seed);shell("/usr/bin/hdiutil",["create","-size",size,"-format","UDRW","-nospotlight","-fs","Case-sensitive APFS","-volname","semio","-srcfolder",seed,image]);shardRmV1(seed,{recursive:true});shardMkdirV1(point,{recursive:true});shell("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",point,image]);made.push(point);};
 try{
  attach(shardJoinV1(directory,"fixed.dmg"),root,"64m");shardMkdirV1(shardJoinV1(directory,"s","w"),{recursive:true});attach(shardJoinV1(directory,"s","w","fixed.dmg"),mount,"32m");
  const device=(path:string)=>Number(shell("/usr/bin/stat",["-f","%d",path]).trim());
  expect(device(mount)).not.toBe(device(root));expect(shardLstatV1(mount).dev).toBe(device(mount));
  const inside=shardJoinV1(mount,"t","x");shardMkdirV1(shardJoinV1(mount,"t"),{recursive:true});
  expect(()=>requireNativeStoragePathV1(root,inside)).toThrow("Native storage path crosses filesystem boundary");
  shardAppendV1(directory,{type:"born",id:"w",key:"w",root:0,path:"u/w",capacityBytes:1073741824,atMs:1});
  expect(requireNativeStoragePathV1(root,inside)).toBe(inside);expect(requireNativeStoragePathV1(root,mount)).toBe(mount);
  shardMkdirV1(shardJoinV1(root,"u","other"),{recursive:true});expect(requireNativeStoragePathV1(root,shardJoinV1(root,"u","other","y"))).toBe(shardJoinV1(root,"u","other","y"));
  shardAppendV1(directory,{type:"retired",id:"w",atMs:2});
  expect(()=>requireNativeStoragePathV1(root,inside)).toThrow("Native storage path crosses filesystem boundary");
 }finally{for(const point of made.reverse())try{shell("/usr/bin/hdiutil",["detach","-force",point]);}catch{}shardRmV1(directory,{recursive:true,force:true});}
});

test("retiring an image under a checkout is refused while the root node_modules link points into it, a dangling or absent link admits it",()=>{
 const root=shardRealpathV1(shardMkdtempV1(shardJoinV1(shardScratchV1(),"unlinked-"))),directory=shardJoinV1(root,".cache","b","d"),other=shardJoinV1(root,".cache","b","g");
 try{
  shardMkdirV1(shardJoinV1(directory,"m","j","x","node_modules"),{recursive:true});shardMkdirV1(other,{recursive:true});
  expect(()=>requireNativeImageUnlinkedV1(directory)).not.toThrow();
  const made=shardSpawnV1("ln",["-s",shardJoinV1(directory,"m","j","x","node_modules"),shardJoinV1(root,"node_modules")]);expect(made.status).toBe(0);
  expect(()=>requireNativeImageUnlinkedV1(directory)).toThrow("Live link");
  expect(nativeImageLinkedV1(directory)).toBe(true);expect(nativeImageLinkedV1(other)).toBe(false);
  expect(()=>requireNativeImageUnlinkedV1(other)).not.toThrow();
  shardRmV1(shardJoinV1(directory,"m"),{recursive:true});
  expect(()=>requireNativeImageUnlinkedV1(directory)).not.toThrow();expect(nativeImageLinkedV1(directory)).toBe(false);
 }finally{shardRmV1(root,{recursive:true,force:true});}
});
