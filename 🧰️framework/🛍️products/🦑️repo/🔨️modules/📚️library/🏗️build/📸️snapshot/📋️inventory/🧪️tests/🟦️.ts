import {expect,test} from "bun:test";
import {chmod,copyFile,lstat,mkdir,mkdtemp,readFile,rm,symlink,writeFile} from "node:fs/promises";
import {rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import orderedPaths from "./ordered-paths.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {snapshotCaptureV1,snapshotEnumerateV1,snapshotFingerprintV1} from "../../🟦️.ts";
import {type SnapshotPolicyV1} from "../../🪨️lane-store/🟦️.ts";
import {snapshotHoldCutV1,snapshotJudgeV1} from "../../🧊️frozen/🟦️.ts";
import {snapshotNativeDeltaV1,snapshotNativeFingerprintsV1,snapshotNativePathsV1} from "../🟦️.ts";

const worker=process.env.SEMIO_TEST_SNAPSHOT_WORKER,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR,python=Bun.which("python3")??Bun.which("python");
const protocol=schema.definitions.Protocol.const;
const requirePython=()=>{if(!python)throw Error("python3 is required by this test; it never skips silently");};
const from=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const limits={...policy,roots:fixture.roots,rustRoots:fixture.rustRoots,rootInputs:fixture.rootInputs,excludedSegments:fixture.excludedSegments} as SnapshotPolicyV1;

async function scratch(run:(parent:string,root:string)=>Promise<void>){
 if(!worker)throw Error("SEMIO_TEST_SNAPSHOT_WORKER must name the repo binary built from this tree; this test never skips silently");
 expect(artifacts).toBeDefined();
 const parent=await mkdtemp(join(artifacts!,"snapshot-scan-")),root=join(parent,"root");
 try{
  for(const name of fixture.files){
   if(process.platform==="win32"&&name.includes("\n"))continue;
   const path=join(root,name);
   await mkdir(dirname(path),{recursive:true});await writeFile(path,name);
  }
  if(process.platform!=="win32")await chmod(join(root,"top.log"),0o645);
  for(const [name,target] of fixture.links){
   try{await symlink(target!,join(root,name!),name==="src/directory-link"?"dir":"file");}
   catch(error){if(process.platform!=="win32"||!["EPERM","EACCES"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
  }
  await run(parent,root);
 }finally{await rm(parent,{recursive:true,force:true});}
}

test("native source inventory preserves exact closure and raw bigint lstat identities",()=>scratch(async(_parent,root)=>{
 requirePython();
 const request={root,roots:fixture.roots,rustRoots:fixture.rustRoots,rootInputs:fixture.rootInputs,excludedSegments:fixture.excludedSegments,heavyMembers:fixture.heavyMembers};
 const ajv=new Ajv({strict:false}),contract=(member:string)=>ajv.compile({...schema,$ref:"#/definitions/"+member});
 const version=schema.definitions.Request.properties.version.const;
 expect(contract("Request")({version,...request})).toBe(true);
 const listed=Bun.spawnSync([worker!,protocol.argument],{stdin:Buffer.from(JSON.stringify({version,...request}))});
 expect(listed.exitCode,listed.stderr.toString()).toBe(0);
 const [ready,...packets]=listed.stdout.toString().trimEnd().split("\n"),footer=JSON.parse(packets.pop()!),rows=packets.map(line=>JSON.parse(line));
 expect(ready).toBe(protocol.ready);
 expect(contract("Complete")(footer)).toBe(true);
 expect(footer.rows).toBe(rows.length);
 const observation=contract("Observation");
 expect(rows.every(row=>observation(row))).toBe(true);
 const oracle=Bun.spawnSync([python!,"-I",from("./🐍️.py"),root,from("./🔣️.json")]);
 expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
 const expected=JSON.parse(oracle.stdout.toString());
 const native=await snapshotNativeFingerprintsV1(request,undefined,undefined,worker);
 const javascript=new Map(Array.from(snapshotEnumerateV1(root,fixture.heavyMembers,limits),([path,stat])=>[path,snapshotFingerprintV1(stat)]));
 expect(native).toEqual(javascript);
 expect(native!.has("src/🟦️.tsx")).toBe(true);
 expect(native!.has("src/.🟦️.tsx.set-1798657703509-000000-g1-m21")).toBe(false);
 expect(native!.has("src/.authored.set-1798657703509-000000-G1")).toBe(true);
 expect(await snapshotNativeFingerprintsV1(request,undefined,undefined,join(root,"missing-worker"))).toBeUndefined();
 await expect(snapshotNativeFingerprintsV1(request,AbortSignal.abort(Error("cancel before birth")),undefined,worker)).rejects.toThrow("cancel before birth");
 expect([...native!.keys()].sort()).toEqual(expected.map((row:string[])=>row[0]).sort());
 if(process.platform!=="win32")expect(new Map(rows.map(row=>[row[0],row]))).toEqual(new Map(expected.map((row:string[])=>[row[0],row])));
 const escape=Bun.spawnSync([worker!,protocol.argument],{stdin:Buffer.from(JSON.stringify({version,...request,roots:["../"]}))});
 expect(escape.exitCode).toBe(2);expect(escape.stdout.length).toBe(0);
}));

test("capture uses native observations through retry, warm verification and cancellation",()=>scratch(async(parent,root)=>{
 const before=process.env[protocol.environment],base=join(parent,"snap");
 process.env[protocol.environment]=worker;
 try{
  const path=join(root,"src/nested/data"),rounds:number[]=[];
  const request={root,lane:"fixture"},ports={base,heavyMembers:fixture.heavyMembers,link:async()=>{},sleep:async()=>{}};
  let attempts=0;
  const first=await snapshotCaptureV1(request,{...ports,beforeRound(round){rounds.push(round);},afterCopy(copied){
   if(rounds.length===1&&copied==="src/nested/data"&&++attempts===1){rmSync(join(root,"src/.🟦️.tsx.set-1798657703509-000000-g1-m21"));writeFileSync(path,"edited during clone");}
  }},limits);
  expect(attempts).toBe(2);
  expect(first.consistent).toBe(true);
  expect(first.files).toBe(snapshotEnumerateV1(root,fixture.heavyMembers,limits).size);
  expect(first.rounds).toBe(2);
  const manifest=join(base,"fixture.manifest.json"),beforeWarm=await lstat(manifest,{bigint:true});
  const retained=await readFile(manifest);
  await expect(snapshotCaptureV1(request,{...ports,beforeRound(){throw Error("cancel before snapshot mutation");}},limits)).rejects.toThrow("cancel before snapshot mutation");
  expect(await readFile(manifest)).toEqual(retained);
  const warm=await snapshotCaptureV1(request,ports,limits);
  expect((await lstat(manifest,{bigint:true})).ino).toBe(beforeWarm.ino);
  expect(await readFile(manifest)).toEqual(retained);
  if(process.platform!=="win32")expect((await lstat(join(base,"fixture","crates","held-link"))).isSymbolicLink()).toBe(true);
  expect(warm.digest).toBe(first.digest);expect(warm.copied).toBe(0);expect(warm.rounds).toBe(1);
  await writeFile(path,"different observed bytes");
  const changed=await snapshotCaptureV1(request,ports,limits);
  expect(changed.consistent).toBe(true);expect(changed.copied).toBe(1);expect(changed.digest).not.toBe(first.digest);
  const controller=new AbortController();let sawRow=false;
  const pending=snapshotNativeFingerprintsV1({root,roots:fixture.roots,rustRoots:fixture.rustRoots,rootInputs:fixture.rootInputs,excludedSegments:fixture.excludedSegments,heavyMembers:fixture.heavyMembers},controller.signal,()=>{
   sawRow=true;controller.abort(Error("cancel snapshot enumeration"));return undefined;
  },worker);
  await expect(pending).rejects.toThrow("cancel snapshot enumeration");
  expect(sawRow).toBe(true);
 }finally{if(before===undefined)delete process.env[protocol.environment];else process.env[protocol.environment]=before;}
}));

test("whole-closure verdict observes additions, removals and cancellation through the native inventory",()=>scratch(async(parent,root)=>{
 const before=process.env[protocol.environment];
 process.env[protocol.environment]=worker;
 try{
  const prints=new Map(Array.from(snapshotEnumerateV1(root,fixture.heavyMembers,limits),([path,stat])=>[path,snapshotFingerprintV1(stat)]));
  const request={liveRoot:root,snapshotRoot:root,usedFile:join(parent,"unused"),readCut:()=>({prints,hashes:new Map()}),heavyMembers:fixture.heavyMembers,adopted:new Map()};
  const manifest=join(parent,"admitted.json");
  await writeFile(manifest,JSON.stringify({version:1,open:false,entries:Object.fromEntries([...prints].map(([name,identity])=>[name,[identity,"content"]]))}));
  const reference=snapshotHoldCutV1(manifest),leased={...request,reference};
  try{
  await rm(join(root,"src/nested/data"));await writeFile(join(root,"src/nested/new"),"new");
  expect(await snapshotJudgeV1(request,limits)).toEqual({kind:"void",used:prints.size,changed:["src/nested/data","src/nested/new"]});
  expect(await snapshotJudgeV1(leased,limits)).toEqual(await snapshotJudgeV1(request,limits));
  const adopted=new Map([["src/nested/new",new Bun.CryptoHasher("sha256").update("new").digest("hex")]]);
  expect(await snapshotJudgeV1({...leased,adopted},limits)).toEqual({kind:"void",used:prints.size,changed:["src/nested/data"]});
  await writeFile(manifest,JSON.stringify({version:1,open:true,entries:{}}));
  expect(await snapshotJudgeV1(leased,limits)).toEqual(await snapshotJudgeV1(request,limits));
  }finally{reference.close();}
  await expect(snapshotJudgeV1(request,limits,AbortSignal.abort(Error("cancel verdict")))).rejects.toThrow("cancel verdict");
 }finally{if(before===undefined)delete process.env[protocol.environment];else process.env[protocol.environment]=before;}
}));

test("native source delta emits only files that differ from a sealed cut",()=>scratch(async(parent,root)=>{
 requirePython();
 const request={version:schema.definitions.Request.properties.version.const,root,roots:fixture.roots,rustRoots:fixture.rustRoots,rootInputs:fixture.rootInputs,excludedSegments:fixture.excludedSegments,heavyMembers:fixture.heavyMembers,cut:join(parent,"cut")};
 const expectedFixture=join(parent,"expected.json");
 await writeFile(expectedFixture,JSON.stringify({expected:[...fixture.expected,"src/new.ts"]}));
 const oracle=()=>{
  const process=Bun.spawnSync([python!,"-I",from("./🐍️.py"),root,expectedFixture]);
  expect(process.exitCode,process.stderr.toString()).toBe(0);
  return new Map<string,string>(JSON.parse(process.stdout.toString()).map(([path,size,time,inode,executable,link]:[string,string,string,string,boolean,string|null])=>[path,[size,time,inode,executable?"x":"-",link??""].join(":")]));
 };
 const before=oracle(),entries=Object.fromEntries([...before].map(([path,identity])=>[path,[identity,"content"]]));
 await writeFile(request.cut,JSON.stringify({version:1,open:false,entries}));
 await writeFile(join(root,"src/new.ts"),"new");await rm(join(root,"top.log"),{force:true});
 const existing=[...before.keys()].find(path=>path.startsWith("src/")&&fixture.files.includes(path))!;
 await writeFile(join(root,existing),"changed identity length");
 const result=Bun.spawnSync([worker!,protocol.deltaArgument],{stdin:Buffer.from(JSON.stringify(request))});
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 const [ready,...lines]=result.stdout.toString().trimEnd().split("\n");
 expect(ready).toBe(protocol.deltaReady);
 const footer=JSON.parse(lines.pop()!);
 expect(footer.rows).toBe(lines.length);
 const rows=lines.map(line=>JSON.parse(line)),after=oracle(),expected=[...new Set([...before.keys(),...after.keys()])].filter(name=>before.get(name)!==after.get(name));
 expect(rows.map(row=>row[0]).sort()).toEqual(expected.sort());
 const ajv=new Ajv({strict:false}),removed=ajv.compile({...schema,$ref:"#/definitions/Removed"}),observed=ajv.compile({...schema,$ref:"#/definitions/Observation"});
 for(const row of rows)expect(after.has(row[0])?observed(row):removed(row)).toBe(true);
 const changes=await snapshotNativeDeltaV1(request,request.cut,undefined,undefined,worker);
 expect(changes?.todo.sort()).toEqual(expected.filter(name=>after.has(name)).sort());
 expect(changes?.gone.sort()).toEqual(expected.filter(name=>!after.has(name)).sort());
 const adjustments=expected.map(path=>[path,after.get(path)??null]);
 const scan=(changes:unknown)=>Bun.spawnSync([worker!,protocol.deltaArgument],{stdin:Buffer.from(JSON.stringify({...request,adjustments:changes}))});
 expect(ajv.compile({...schema,$ref:"#/definitions/DeltaRequest"})({...request,adjustments})).toBe(true);
 const settled=scan(adjustments);
 expect(settled.exitCode).toBe(0);
 expect(JSON.parse(settled.stdout.toString().trimEnd().split("\n").at(-1)!)).toMatchObject({rows:0});
 await writeFile(join(root,"top.log"),"reappeared");await rm(join(root,"src/new.ts"));
 const again=scan(adjustments);
 expect(again.exitCode).toBe(0);
 expect(again.stdout.toString().trimEnd().split("\n").slice(1,-1).map(line=>JSON.parse(line)[0]).sort()).toEqual(["src/new.ts","top.log"]);
 expect(scan([adjustments[0],adjustments[0]]).exitCode).toBe(2);
 expect(scan([["../escape",null]]).exitCode).toBe(2);
 const aborted=new AbortController();aborted.abort(new Error("stop delta"));
 await expect(snapshotNativeDeltaV1(request,request.cut,aborted.signal,undefined,worker)).rejects.toThrow("stop delta");
 await writeFile(request.cut,JSON.stringify({version:1,open:true,entries:{}}));
 await expect(snapshotNativeDeltaV1(request,request.cut,undefined,undefined,worker)).rejects.toThrow("invalid-source-snapshot-inventory");
}));

test("empty baseline inventory retains unique ordered paths and matches the independent closure oracle",()=>scratch(async(_parent,root)=>{
 requirePython();
 const request={root,roots:[...fixture.roots,fixture.roots[0]!],rustRoots:fixture.rustRoots,rootInputs:fixture.rootInputs,excludedSegments:fixture.excludedSegments,heavyMembers:fixture.heavyMembers};
 const paths=await snapshotNativePathsV1(request,undefined,undefined,worker);
 const oracle=Bun.spawnSync([python!,"-I",from("./🐍️.py"),root,from("./🔣️.json")]);
 expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
 expect([...paths!].sort()).toEqual(JSON.parse(oracle.stdout.toString()).map((row:string[])=>row[0]).sort());
 expect(new Set(paths).size).toBe(paths!.length);
 expect(await snapshotNativePathsV1(request,undefined,undefined,join(root,"missing-worker"))).toBeUndefined();
 expect(await snapshotNativePathsV1(request,undefined,()=>"mismatch",worker)).toBeUndefined();
 await expect(snapshotNativePathsV1(request,AbortSignal.abort(Error("cancel paths")),undefined,worker)).rejects.toThrow("cancel paths");
}));

test("duplicate inventory rows preserve the first map key order",()=>{
 const fingerprints=new Map<string,string>(),paths=new Set<string>();
 for(const [path,...identity] of orderedPaths.rows){fingerprints.set(path as string,JSON.stringify(identity));paths.add(path as string);}
 expect([...paths]).toEqual(orderedPaths.expected);
 expect([...paths]).toEqual([...fingerprints.keys()]);
});

test.skipIf(process.platform==="win32")("validated native stream preserves first insertion order and rejects incomplete streams",()=>scratch(async(parent,root)=>{
 requirePython();
 const executable=join(parent,"ordered-worker"),stream=join(root,"ordered-stream.json");
 await copyFile(from("./ordered-worker.py"),executable);await chmod(executable,0o755);
 const request={root,roots:fixture.roots,rustRoots:fixture.rustRoots,rootInputs:fixture.rootInputs,excludedSegments:fixture.excludedSegments,heavyMembers:fixture.heavyMembers};
 const prefix=protocol.ready+"\n"+orderedPaths.rows.map(row=>JSON.stringify(row)).join("\n")+"\n";
 await writeFile(stream,prefix+JSON.stringify({version:1,rows:orderedPaths.rows.length,bulkDirectories:0})+"\n");
 expect(await snapshotNativePathsV1(request,undefined,undefined,executable)).toEqual(orderedPaths.expected);
 const map=await snapshotNativeFingerprintsV1(request,undefined,undefined,executable);
 expect([...map!.keys()]).toEqual(orderedPaths.expected);
 expect(await snapshotNativePathsV1(request,undefined,()=>"mismatch",executable)).toBeUndefined();
 const controller=new AbortController();
 await expect(snapshotNativePathsV1(request,controller.signal,()=>{controller.abort(Error("cancel stream"));return undefined;},executable)).rejects.toThrow("cancel stream");
 await writeFile(stream,prefix+JSON.stringify({version:1,rows:0,bulkDirectories:0})+"\n");
 await expect(snapshotNativePathsV1(request,undefined,undefined,executable)).rejects.toThrow();
 await writeFile(stream,prefix);
 await expect(snapshotNativePathsV1(request,undefined,undefined,executable)).rejects.toThrow();
}));
