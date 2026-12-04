import{physicalSourceOriginV1}from"../../../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import{createHash}from"node:crypto";
import{dirname,basename,resolve,relative,isAbsolute,sep}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import closureSchema from"../../../../🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json";
import ts from"typescript";
import{link,lstat,mkdir,mkdtemp,readFile,rm,writeFile}from"node:fs/promises";
import{tmpdir}from"node:os";
import markerReads from"./🧫️fixtures/marker-read.json";
import{join}from"node:path";
import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{planRepositoryGraphFormatV1,readStableV1}from"../🟦️.ts";
import{concurrentEditV1,churnProtocolV1}from"../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import fixture from"./🧫️fixtures/🔣️.json";
test("Graph format identity refuses unmarked populated stores against SQLite",()=>{const db=new Database(":memory:"),valid=new Ajv({strict:true}).compile(schema),marker={version:1,partition:"graph",format:"graph-records-v3",snapshotVersion:2,recordEncoding:"gzip",backing:"3:9"};try{expect(valid(fixture)).toBe(true);for(const row of fixture.cases){const value:any=row.marker==="missing"?null:{...marker};if(row.marker==="old")value.snapshotVersion=1;if(row.marker==="foreign-format")value.format="other";if(row.marker==="foreign-backing")value.backing="4:9";if(row.marker==="extra")value.extra=true;const plan=planRepositoryGraphFormatV1({marker:value,allocationCount:row.allocationCount,names:row.entries,identity:{root:"1:2",backing:row.marker==="reboot"?"7:3:9":"1:3:9"}}),accepted=!plan.discard,initialize=plan.initialize;expect(plan.discard,row.id).toBe(row.discard);const result=db.query("select case when ?1 in('current','reboot') then 1 when ?1='missing' and ?2=0 and not exists(select 1 from json_each(?3) where value not in ('storage-events.jsonl','storage-checkpoint.jsonl','.fseventsd','.metadata_never_index')) then 1 else 0 end accepted").get(row.marker,row.allocationCount,JSON.stringify(row.entries))as{accepted:number};expect(accepted,row.id).toBe(Boolean(result.accepted));expect(accepted,row.id).toBe(row.accepted);expect(initialize,row.id).toBe(row.initialize);}}finally{db.close();}},60000);

test("Graph format discovery bounds entries and preserves the first close failure",async()=>{const source=await readFile(new URL("../🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL)),"utf8"),tree=ts.createSourceFile("format.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((value):value is ts.FunctionDeclaration=>ts.isFunctionDeclaration(value)&&value.name?.text==="graphFormatNamesV1");expect(node).toBeDefined();const code=ts.transpileModule(node!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,db=new Database(":memory:");try{for(const row of fixture.physicalCases){let closed=0,read=0,stats=0,failed=false,primary:unknown;const stamp=(root:boolean)=>({dev:row.scenario==="foreign-device"&&!root?2n:1n,ino:root?1n:2n,mode:1n,nlink:row.scenario==="hardlink"&&!root?2n:1n,mtimeNs:row.scenario==="close-mutation"&&closed?1n:0n,ctimeNs:0n,isDirectory:()=>root||row.scenario==="wrong-kind",isFile:()=>!root&&row.scenario!=="wrong-kind",isSymbolicLink:()=>!root&&row.scenario==="symlink"}),run=Function("P","lstatSync","opendirSync","join",code+";return graphFormatNamesV1")(schema.$defs.Protocol.const,(name:string)=>{stats++;return stamp(name==="/r");},()=>({readSync(){read++;if(row.scenario==="first-undefined")throw undefined;if(row.scenario==="overflow")return{name:"storage-events.jsonl"};return read===1?{name:row.scenario==="long-name"?"x".repeat(256):"storage-events.jsonl"}:null;},closeSync(){closed++;if(row.scenario==="first-undefined")throw Error("secondary close");}}),join);try{run("/r",()=>{});}catch(error){failed=true;primary=error;}const oracle=db.query("select ?1='ordinary' accepted").get(row.scenario)as{accepted:number};expect(!failed,row.id).toBe(Boolean(oracle.accepted));expect(!failed,row.id).toBe(row.accepted);expect(closed,row.id).toBe(1);expect(read,row.id).toBeLessThanOrEqual(schema.$defs.Protocol.const.maximumEntries+1);if(row.scenario==="first-undefined")expect(primary).toBeUndefined();if(row.scenario==="long-name")expect(stats).toBe(2);}}finally{db.close();}},60000);

test("Graph format markers retain a closed scanned worker role",async()=>{const [parent,worker]=await Promise.all([readFile(new URL("../../../../🕸️graph/📏️headroom/🧾️closures/🏷️names/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL)),"utf8"),readFile(new URL("../../../../🕸️graph/📏️headroom/🧾️closures/👷️closure-read-worker/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL)),"utf8")]),parentTree=ts.createSourceFile("closures.ts",parent,ts.ScriptTarget.Latest,true),workerTree=ts.createSourceFile("worker.mjs",worker,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),roleNode=parentTree.statements.find((value):value is ts.FunctionDeclaration=>ts.isFunctionDeclaration(value)&&value.name?.text==="role"),names=["payload","references","parse","closurePayloadRefusalContextV1"],nodes=workerTree.statements.filter((value):value is ts.FunctionDeclaration=>ts.isFunctionDeclaration(value)&&names.includes(value.name?.text??""));expect(nodes).toHaveLength(names.length);expect(roleNode).toBeDefined();const role=Function(ts.transpileModule(roleNode!.getText(parentTree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return role")(),code=nodes.map(node=>node.getText(workerTree)).join("\n"),db=new Database(":memory:");try{expect(role("format.json")).toBe("store-format");expect(()=>role("other-format.json")).toThrow();for(const row of fixture.workerCases){const value:any={version:1,partition:"graph",format:"graph-records-v3",snapshotVersion:2,recordEncoding:"gzip",backing:"3:9"};if(row.mutation==="extra-reference")value.reference="SEMIO_SOURCE_CLOSURE_"+"a".repeat(64);if(row.mutation==="version")value.snapshotVersion=1;let bytes=Buffer.from(JSON.stringify(value));if(row.mutation==="oversize")bytes=Buffer.alloc(schema.$defs.Protocol.const.maximumBytes+1,32);const actual=Function("P","document","graphStoreFormatSchema","validateJsonSchemaSubset","bytesAt","hash","dirname","join","basename","resolve","relative","isAbsolute","sep",code+";return payload")(closureSchema.definitions.Protocol.const,closureSchema,schema,validateJsonSchemaSubset,()=>bytes,(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex"),dirname,join,basename,resolve,relative,isAbsolute,sep);let accepted=false,result:any;try{result=actual({kind:"store-format",path:"/r/format.json"},"/repo",{remaining:8192},"/r");accepted=true;}catch(error){expect((error as any).closurePayloadRefusal?.check,row.id).toBe("store-format");}const oracle=db.query("select ?1='none' accepted").get(row.mutation)as{accepted:number};expect(accepted,row.id).toBe(Boolean(oracle.accepted));expect(accepted,row.id).toBe(row.accepted);if(accepted)expect(result.references).toEqual([]);}}finally{db.close();}},60000);

test("Graph format initialization reopens the consumed image before Store admission",async()=>{const text=await readFile(new URL("../../🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL)),"utf8"),tree=ts.createSourceFile("store.ts",text,ts.ScriptTarget.Latest,true),node=tree.statements.find((value):value is ts.FunctionDeclaration=>ts.isFunctionDeclaration(value)&&value.name?.text==="openRepositoryCacheStoreImageV1");expect(node).toBeDefined();const code=ts.transpileModule(node!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,db=new Database(":memory:");try{for(const row of fixture.lifetimeCases){let opens=0,closes=0,failed=false,failure:unknown;let resets=0;const primary=Object.freeze({id:row.id}),discard=Object.freeze({id:"discard"}),invocation={},control={},events:string[]=[],images:any[]=[],actual=Function("openRepositoryCachePartitionV1","requireRepositoryGraphStoreFormatV1","graphStoreDiscardedV1","resetInactiveRepositoryCacheNamespaceV1","profilePhaseV1",code+";return openRepositoryCacheStoreImageV1")(async(_workspace:string,id:string,phase:unknown)=>{expect(id).toBe("graph");expect(phase).toBe(control);const image:any={index:++opens,closed:false,consumed:false,close:async()=>{events.push("close:"+image.index);closes++;image.closed=true;if(row.id==="close-refusal")throw primary;}};images.push(image);events.push("open:"+image.index);return image;},async(_workspace:string,image:any,phase:unknown)=>{expect(phase).toBe(control);expect(image.closed).toBe(false);events.push("format:"+image.index);if(row.id==="first-refusal"||row.id==="second-refusal"&&image.index===2)throw primary;if(row.id==="discard-rebuild"&&image.index===1||row.id==="discard-twice"&&image.index<3)throw discard;image.consumed=row.id!=="current"&&(image.index===1||row.id==="second-consumed"||row.id==="discard-rebuild"&&image.index===2);return{consumed:image.consumed};},(error:unknown)=>error===discard,async(actualInvocation:unknown,phase:unknown,profile:string)=>{expect(actualInvocation).toBe(invocation);expect(phase).toBe(control);expect(profile).toBe("graph");events.push("reset");resets++;return{};},(_name:string,run:()=>unknown)=>run());try{const image=await actual("/repo","graph",control,invocation);expect(image.closed).toBe(false);expect(image.consumed).toBe(false);events.push("admit:"+image.index);}catch(error){failed=true;failure=error;}const oracle=db.query("select ?1 in('current','initialize','discard-rebuild') accepted,case when ?1='discard-rebuild' then 3 when ?1 in('initialize','second-consumed','second-refusal','discard-twice') then 2 else 1 end opens").get(row.id)as{accepted:number;opens:number};expect(!failed,row.id).toBe(Boolean(oracle.accepted));expect(!failed,row.id).toBe(row.accepted);expect(opens,row.id).toBe(oracle.opens);expect(opens,row.id).toBe(row.opens);expect(closes,row.id).toBe(row.closes);expect(resets,row.id).toBe(row.resets);if(row.id==="discard-rebuild")expect(events).toEqual(["open:1","format:1","close:1","reset","open:2","format:2","close:2","open:3","format:3","admit:3"]);if(row.id==="discard-twice")expect(failure).toBe(discard);if(row.id==="initialize")expect(events).toEqual(["open:1","format:1","close:1","open:2","format:2","admit:2"]);if(row.id.endsWith("refusal"))expect(failure).toBe(primary);}}finally{db.close();}});
test("Graph format reads repeat both racing root refusals as the churn policy declares and refuse everything else at once",async()=>{for(const message of["Original relative directory facts changed","Original relative root descriptor changed"]){let calls=0,checks=0;const value=await readStableV1(async()=>{if(++calls<3)throw concurrentEditV1("roster","/image/root",message);return"marker";},()=>{checks++;});expect([value,calls,checks]).toEqual(["marker",3,3]);}let calls=0;await expect(readStableV1(async()=>{calls++;throw Error("Original physical relative root directory required");},()=>{})).rejects.toThrow("Original physical relative root directory required");expect(calls).toBe(1);let always=0;await expect(readStableV1(async()=>{always++;throw concurrentEditV1("descriptor","/image/root","Original relative root descriptor changed");},()=>{})).rejects.toMatchObject({code:churnProtocolV1().concurrentEditCode,path:"/image/root",reason:"descriptor",attempts:churnProtocolV1().profiles.read.maximumAttempts});expect(always).toBe(churnProtocolV1().profiles.read.maximumAttempts);},30000);
test("a pinned run never reads a store of another format: the marker is validated against the loaded format, so an older or newer image is refused and only an equal one is read",async()=>{
 const{withImplementationPinV1}=await import("../../../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs"),marker={version:1,partition:"graph",format:"graph-records-v3",snapshotVersion:2,recordEncoding:"gzip",backing:"3:9"},identity={root:"1:2",backing:"1:3:9"},plan=(value:unknown)=>planRepositoryGraphFormatV1({marker:value,allocationCount:0,names:[],identity});
 const outcomes=await withImplementationPinV1(async()=>[{...marker},{...marker,format:"graph-records-v2"},{...marker,snapshotVersion:3},{...marker,snapshotVersion:1}].map(value=>{const row=plan(value);return row.discard?"discard":row.initialize?"initialize":"read";}));
 expect(outcomes).toEqual(["read","discard","discard","discard"]);expect(identity.backing).toBe("1:3:9");
});
test("a regrow that changes only the backing size keeps the store readable; another inode is discarded for a rebuild",()=>{
 const marker={version:1,partition:"graph",format:"graph-records-v3",snapshotVersion:2,recordEncoding:"gzip",backing:"711799973:19326345216"};
 const plan=(backing:string)=>planRepositoryGraphFormatV1({marker,allocationCount:0,names:[],identity:{root:"1:2",backing}});
 expect(plan("16777231:711799973:28990021632")).toEqual({initialize:false,discard:false});
 expect(plan("16777231:711799973:19326345216").initialize).toBe(false);
 expect(plan("16777231:711799974:19326345216").discard).toBe(true);
});

test("the discard table equals an independent Python oracle over the same rows, so a record of another format is a cache miss and never a refusal",()=>{
 const marker={version:1,partition:"graph",format:schema.$defs.Protocol.const.format,snapshotVersion:2,recordEncoding:"gzip",backing:"3:9"},mutate=(id:string):any=>id==="missing"?null:id==="old"?{...marker,snapshotVersion:1}:id==="foreign-format"?{...marker,format:"graph-records-v2"}:id==="foreign-backing"?{...marker,backing:"4:9"}:id==="extra"?{...marker,extra:true}:{...marker};
 const rows=fixture.cases.map(row=>({id:row.id,marker:mutate(row.marker),allocationCount:row.allocationCount,names:row.entries,identityBacking:row.marker==="reboot"?"7:3:9":"1:3:9"}));
 rows.push({id:"previous-format-v2",marker:{...marker,format:"graph-records-v2"},allocationCount:0,names:[],identityBacking:"1:3:9"},{id:"short-backing",marker:{...marker,backing:"x"},allocationCount:0,names:[],identityBacking:"1:3:9"});
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({protocol:schema.$defs.Protocol.const,rows}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout),ours=rows.map(row=>planRepositoryGraphFormatV1({marker:row.marker,allocationCount:row.allocationCount,names:row.names,identity:{root:"1:2",backing:row.identityBacking}}));
 expect(ours).toEqual(oracle);
 expect(ours.slice(-2).map(row=>row.discard)).toEqual([true,true]);
});

test("the physical marker corpus agrees with the filesystem and Ajv", async () => {
 const home=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"marker-oracle-"));
 const valid=new Ajv({strict:true}).compile(schema.$defs.Marker);
 try {
  const backing=join(home,"fixed.img");
  await writeFile(backing,new Uint8Array(16));
  const inode=(await lstat(backing,{bigint:true})).ino.toString(),protocol=schema.$defs.Protocol.const;
  for(const row of markerReads){
   const root=join(home,row.case),file=join(root,protocol.file);
   await mkdir(root);
   const payload={version:protocol.version,partition:protocol.partition,format:protocol.format,snapshotVersion:protocol.snapshotVersion,recordEncoding:protocol.recordEncoding,backing:inode+":16"};
   switch(row.case){
    case "absent": case "cancelled": break;
    case "current": await writeFile(file,JSON.stringify(payload));break;
    case "foreign": await writeFile(file,"{}");break;
    case "malformed": await writeFile(file,"{");break;
    case "invalid-utf8": await writeFile(file,new Uint8Array([255]));break;
    case "oversize": await writeFile(file,new Uint8Array(protocol.maximumBytes+1));break;
    case "directory": await mkdir(file);break;
    case "hardlink": await writeFile(file,JSON.stringify(payload));await link(file,join(root,"alias"));break;
    default: throw Error(row.case);
   }
   let outcome:string;
   try {
    if(row.case==="cancelled")outcome="cancelled";
    else {
     const info=await lstat(file);
     if(!info.isFile()||info.nlink!==1||info.size>protocol.maximumBytes)outcome="refused";
     else {
      const value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(await readFile(file)));
      outcome=valid(value)&&String(value.backing).split(":")[0]===inode?"current":"discard";
     }
    }
   } catch(error){outcome=(error as NodeJS.ErrnoException).code==="ENOENT"?"missing":"refused";}
   expect(outcome,row.case).toBe(row.outcome);
  }
 } finally {await rm(home,{recursive:true,force:true});}
});
