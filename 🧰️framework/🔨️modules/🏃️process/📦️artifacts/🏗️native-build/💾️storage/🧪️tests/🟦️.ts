import {hermeticScratchRootV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {verifyCapturedCargoArtifactsV1} from "../../🟦️.ts";
import {CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1} from "../../🧾️receipt/🟦️.ts";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,readdirSync,writeFileSync,readFileSync,rmSync} from "node:fs";
import {createRequire} from "node:module";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import{acquireNativeStorageV1,ordinaryNativeStoragePortV1}from"../🟦️.ts";
import{nativeStorageStateV1,nativeStorageEventV1,nativeStorageUsedBytesV1,type NativeStorageEventV1}from"../📜️journal/🟦️.ts";
import {buildCargoArtifacts} from "../../🟦️.ts";
import type {ResourceLeaseControl} from "../../../../🔒️leases/🟦️.ts";

const artifacts=hermeticScratchRootV1("native-build");
if(!artifacts)throw Error("Original test artifact directory required");

test("system image information uses complete bounded structured capture beyond the diagnostic tail",async()=>{
 const row=fixture.imageInformationCapture,root=mkdtempSync(join(artifacts,"pi-")),path=join(root,"info.plist"),{nativeImageInformationV1}=await import("../🍎️image/📥️information/🟦️.ts"),{captureOwnedCommandV1}=await import("../../../../🎛️owned-execution/🟦️.ts"),routing=await import("../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),capacity=await import("../../../../🏗️build/🎟️capacity/🟦️.ts"),database=new Database(":memory:"),escape=(value:string)=>value.replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;"),images=Array.from({length:row.images},(_,index)=>({"image-path":row.imagePath+index,"system-entities":[{"mount-point":row.mountPoint+index}],description:row.description,padding:"x".repeat(row.paddingBytes)})),xml='<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array>'+images.map(image=>'<dict><key>image-path</key><string>'+escape(image["image-path"])+'</string><key>system-entities</key><array><dict><key>mount-point</key><string>'+escape(image["system-entities"][0]!["mount-point"])+'</string></dict></array><key>description</key><string>'+escape(image.description)+'</string><key>padding</key><string>'+image.padding+'</string></dict>').join("")+'</array></dict></plist>';
 try{writeFileSync(path,xml);expect(Buffer.byteLength(xml)).toBeGreaterThan(row.tailBytes);expect(Buffer.byteLength(xml)).toBeLessThan(row.maximumBytes);database.exec("create table images(position integer, image text, mount text, description text, padding text)");for(const[index,image]of images.entries())database.query("insert into images values(?,?,?,?,?)").run(index,image["image-path"],image["system-entities"][0]!["mount-point"],image.description,image.padding);const expected=JSON.parse((database.query("select json_object('images',json_group_array(json_object('image-path',image,'system-entities',json_array(json_object('mount-point',mount)),'description',description,'padding',padding))) as value from (select * from images order by position)").get() as any).value);expect(nativeImageInformationV1(xml)).toEqual(expected);
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"system-image-information-fixture",maximumElapsedMilliseconds:10000},{workspaceRoot:root},Date.now()),async original=>{const control=capacity.scriptCompilerAdmissionControlV1(original,"image:structured-capture",0),command=["-e","process.stdout.write(require('node:fs').readFileSync(process.argv[1]))",path],tail=await captureOwnedCommandV1(process.execPath,command,root,{control});expect(Buffer.byteLength(tail)).toBe(row.tailBytes);expect(()=>nativeImageInformationV1(tail)).toThrow(row.error);const complete=await captureOwnedCommandV1(process.execPath,command,root,{control,output:{maximumBytes:row.maximumBytes,maximumLines:row.maximumLines}});expect(complete).toBe(xml);expect(nativeImageInformationV1(complete)).toEqual(expected);if(process.platform==="darwin"){const oracle=await captureOwnedCommandV1("plutil",["-convert","json","-o","-",path],root,{control,output:{maximumBytes:row.maximumBytes,maximumLines:row.maximumLines}});expect(JSON.parse(oracle)).toEqual(expected);}await expect(captureOwnedCommandV1(process.execPath,["-e","process.stdout.write('x'.repeat(Number(process.argv[1])))",String(row.overflowBytes)],root,{control,output:{maximumBytes:row.maximumBytes,maximumLines:row.maximumLines}})).rejects.toThrow("Owned data capture output limit exceeded");original.control.signal.throwIfAborted();});
  const protocol=schema.definitions.ImageProtocol.const as any;expect(protocol.informationMaximumBytes).toBe(row.maximumBytes);expect(protocol.informationMaximumLines).toBe(row.maximumLines);const parser=createRequire(join(process.cwd(),".nx/installation/package.json"))("typescript"),source=readFileSync(new URL("../🍎️image/🟦️.ts",import.meta.url),"utf8"),tree=parser.createSourceFile("image.ts",source,parser.ScriptTarget.Latest,true),functions=tree.statements.filter((node:any)=>parser.isFunctionDeclaration(node)),informationSource=readFileSync(new URL("../🍎️image/📥️information/🟦️.ts",import.meta.url),"utf8"),informationTree=parser.createSourceFile("information.ts",informationSource,parser.ScriptTarget.Latest,true),helper=informationTree.statements.filter((node:any)=>parser.isFunctionDeclaration(node)).find((node:any)=>node.name?.text==="readNativeImageInformationV1");expect(helper).toBeDefined();const calls:any[]=[];const visit=(node:any)=>{if(parser.isCallExpression(node))calls.push(node);parser.forEachChild(node,visit);};visit(helper);const capture=calls.find(node=>node.expression.getText(informationTree)==="captureOwnedCommandV1");expect(capture.arguments[3].getText(informationTree)).toContain("maximumBytes:protocol.informationMaximumBytes");expect(capture.arguments[3].getText(informationTree)).toContain("maximumLines:protocol.informationMaximumLines");const retire=functions.find((node:any)=>node.name?.text==="retireNativeImageStorageV1"),open=functions.find((node:any)=>node.name?.text==="openNativeImageStorageV1");expect(retire.body.getText(tree)).toContain("await readNativeImageInformationV1(");expect(open.body.getText(tree)).toContain("openPersistentNativeImageV1(options)");const persistent=readFileSync(new URL("../🧹️cleanup/🎛️command/🟦️.ts",import.meta.url),"utf8");expect(persistent).toContain("nativeImageInformationV1(text)");expect(persistent).toContain("maximumLines:limits.maximumOutputLines");
 }finally{database.close();rmSync(root,{recursive:true,force:true});}
},15000);
const ajv=new Ajv({strict:false});ajv.addSchema(schema);
const validate=ajv.getSchema(schema.$id+"#/definitions/Event")!;
const original=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>10000,publish:async()=>{},yieldContinuation:async()=>{}});

test("neutral storage events agree with independent SQLite and preserve charge until physical retirement",()=>{
 for(const row of fixture.cases){
  let state=nativeStorageStateV1(),refused=false;const db=new Database(":memory:");db.exec("CREATE TABLE allocations(id TEXT PRIMARY KEY, bytes INTEGER NOT NULL, phase TEXT NOT NULL)");
  try{for(const event of row.events){expect(validate(event),JSON.stringify(validate.errors)).toBe(true);const used=Number((db.query("SELECT COALESCE(SUM(bytes),0) AS used FROM allocations").get() as {used:number}).used),oracleRefused=event.type==="reserved"&&used+(event as any).allocation.bytes>fixture.capacity;
   if(oracleRefused){expect(()=>nativeStorageEventV1(state,event as NativeStorageEventV1,fixture.capacity)).toThrow("capacity");refused=true;break;}
   state=nativeStorageEventV1(state,event as NativeStorageEventV1,fixture.capacity);
   if(event.type==="reserved")db.query("INSERT INTO allocations VALUES(?,?,?)").run((event as any).allocation.id,(event as any).allocation.bytes,"reserved");else if(event.type==="retired")db.query("DELETE FROM allocations WHERE id=?").run((event as any).id);else db.query("UPDATE allocations SET phase=? WHERE id=?").run(event.type,(event as any).id);
   expect(nativeStorageUsedBytesV1(state)).toBe(Number((db.query("SELECT COALESCE(SUM(bytes),0) AS used FROM allocations").get() as {used:number}).used));
  }expect([nativeStorageUsedBytesV1(state),refused]).toEqual([row.used,row.refused]);}finally{db.close();}
 }
});

test("ordinary filesystem refuses strict storage before ledger, producer or workspace writes",async()=>{
 const root=mkdtempSync(join(artifacts!,"strict-storage-")),policy={version:1 as const,root,leaseDirectory:join(artifacts!,"leases"),capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100};
 await expect(acquireNativeStorageV1({policy,control:original(),port:ordinaryNativeStoragePortV1(),owner:"original",kind:"compiler-workspace",bytes:100})).rejects.toThrow("enforcing storage backend");
 expect(readdirSync(root)).toEqual([]);
});

test("expired or cancelled caller cannot begin a storage observation",async()=>{
 const root=mkdtempSync(join(artifacts!,"strict-control-"));let observations=0;const port={...ordinaryNativeStoragePortV1(),withOperation:<T>(actual:ResourceLeaseControl,run:(control:ResourceLeaseControl)=>Promise<T>)=>run(actual),observe:async()=>{observations++;throw Error("should not observe");}},control=original();
 await expect(acquireNativeStorageV1({policy:{version:1,root,leaseDirectory:join(artifacts!,"leases"),capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100},control:{...control,remainingMilliseconds:()=>0},port,owner:"original",kind:"compiler-workspace",bytes:1})).rejects.toThrow("deadline");expect(observations).toBe(0);
 const abort=new AbortController();abort.abort(Error("original cancellation"));await expect(acquireNativeStorageV1({policy:{version:1,root,leaseDirectory:join(artifacts!,"leases"),capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100},control:{...control,signal:abort.signal},port,owner:"original",kind:"compiler-workspace",bytes:1})).rejects.toThrow("original cancellation");expect(observations).toBe(0);
});

test("actual Cargo dispatch refuses an invented storage receipt before recipe, capture or compiler writes",async()=>{
 const root=mkdtempSync(join(artifacts!,"strict-cargo-")),control=original();let rechecks=0;
 const invented={allocation:{id:"1".repeat(32),owner:"invented",kind:"compiler-workspace",bytes:100,phase:"reserved"},backing:{identity:"invented",root,maximumPhysicalBytes:100},recheck:async()=>{rechecks++;},commit:async()=>{},retire:async()=>{}};
 await expect(buildCargoArtifacts(join(root,"Cargo.toml"),[],{version:1,mode:"prototype",cwd:root,buildDirectory:join(root,"b"),captureDirectory:join(root,"c"),leaseDirectory:join(artifacts!,"leases"),budgetMs:10000},{consume:verifyCapturedCargoArtifactsV1,maximumObservationBytes:CARGO_PROVENANCE_RECEIPT_MAX_BYTES_V1,control,storage:invented as any,sourceBoundary:{version:1,maxSourceBytes:262144,maxSourceFiles:32,maxActiveLines:4000}})).rejects.toThrow("Original issued native storage reservation");expect(rechecks).toBe(0);expect(readdirSync(root).filter(name=>name!==".cache")).toEqual([]);
});

test("neutral journal checkpoint preserves every held phase and sequence with independent SQLite",()=>{
 const db=new Database(":memory:");db.exec("CREATE TABLE held(id TEXT PRIMARY KEY,phase TEXT,bytes INTEGER)");let state=nativeStorageStateV1();
 try{for(const [index,phase] of ["reserved","committed","retiring"].entries()){const allocation={id:String(index+1).repeat(32),owner:"original-checkpoint",kind:"compiler-workspace" as const,bytes:index+1,phase:"reserved" as const};state=nativeStorageEventV1(state,{type:"reserved",allocation},100);if(phase!=="reserved")state=nativeStorageEventV1(state,{type:phase as "committed"|"retiring",id:allocation.id},100);db.query("INSERT INTO held VALUES(?,?,?)").run(allocation.id,phase,index+1);}
  const event={type:"checkpoint",state};expect(validate(event),JSON.stringify(validate.errors)).toBe(true);const replay=nativeStorageEventV1(nativeStorageStateV1(),event as any,100);expect(replay).toEqual(state);expect<unknown[]>(replay.allocations.map(row=>({id:row.id,phase:row.phase,bytes:row.bytes}))).toEqual(db.query("SELECT id,phase,bytes FROM held ORDER BY id").all());expect(nativeStorageUsedBytesV1(replay)).toBe(6);expect(()=>nativeStorageEventV1(state,event as any,100)).toThrow("checkpoint");expect(()=>nativeStorageEventV1(nativeStorageStateV1(),event as any,5)).toThrow("capacity");
 }finally{db.close();}
});
