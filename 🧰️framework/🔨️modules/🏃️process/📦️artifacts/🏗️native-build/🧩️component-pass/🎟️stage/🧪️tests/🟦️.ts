import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import{nativeBuildStageParallelismV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import fixture from"./🧫️fixtures/🔣️.json";
/** 🪜️ Checks actual held-slot DATA against closed stage intent with an independent relational oracle. */
test("neutral native stage capacity intent requires exact admitted worker slots",()=>{const ajv=new Ajv({strict:true}),validate=ajv.compile({...schema.definitions.Request,definitions:schema.definitions}),db=new Database(":memory:");try{for(const row of fixture.cases){const request={capacity:row.capacity,held:row.held,host:row.host};expect(validate(request)).toBe(true);const oracle=db.query("select case when ?in('cleanup','io') and ?=0 then 0 when ?='single' and ?=1 then 1 when ?in('available','parallel') and ? between 1 and ? then ? when ?='whole-host' and ?=? then ? else null end as workers").get(row.capacity,row.held,row.capacity,row.held,row.capacity,row.held,row.host,row.held,row.capacity,row.held,row.host,row.host);if(!oracle||typeof oracle!=="object"||!("workers"in oracle))throw Error("Actual SQLite stage projection absent");expect(oracle.workers).toBe(row.expected);if(row.expected===null)expect(()=>nativeBuildStageParallelismV1(request)).toThrow();else expect(nativeBuildStageParallelismV1(request)).toBe(row.expected);}}finally{db.close();}});

/** 🧵️ Uses the actual token pool and private CPU scope, independently checking real held-slot observations. */
test("actual Native stage retains immutable allotment and tokens through canonical descendants",async()=>{const{withNativeBuildStageCapacityV1}=await import("../🟦️.ts"),{withCompilerCapacityScopeV1,scriptCompilerAdmissionControlV1}=await import("../../../../../🏗️build/🎟️capacity/🟦️.ts"),{createJobserverV1,defaultJobserverStyleV1}=await import("../../../🎰️jobserver/🟦️.ts"),{receiveScriptProcessInvocation,withRequestedIssuedResourceControlV1}=await import("../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts"),{mkdtempSync,rmSync}=await import("node:fs"),{join}=await import("node:path");await receiveScriptProcessInvocation(process.env,async original=>{const output=hermeticScratchRootV1("native-build");if(!output)throw Error("Actual ticket diagnostics required");const directory=mkdtempSync(join(output,"st-")),control=scriptCompilerAdmissionControlV1(original,"test:actual-stage",30000),pool=await createJobserverV1({version:1,tokens:2,style:defaultJobserverStyleV1()},join(directory,"j")),db=new Database(":memory:");db.exec("create table trace(name text primary key,held integer,workers integer)");let detached=false;try{await withCompilerCapacityScopeV1({directory:join(directory,"l"),control,request:{kind:"exact",parallelism:2},environment:{}},async(_,control)=>{let reads=0;expect(()=>withNativeBuildStageCapacityV1({capacity:"single",get directory():string{reads++;throw Error("Unread forged pool directory");},control,environment:{},jobserver:{...pool},ready:async()=>true},async()=>{})).toThrow("Actual live jobserver required");expect(reads).toBe(0);await withNativeBuildStageCapacityV1({capacity:"available",directory:join(directory,"l"),control,environment:{},jobserver:pool,ready:async()=>true},async facts=>{expect(Object.isFrozen(facts)).toBe(true);expect(facts.parallelism).toBe(2);db.query("insert into trace values(?,?,?)").run("available",pool.held(),facts.parallelism);});expect(pool.held()).toBe(0);await withNativeBuildStageCapacityV1({capacity:"single",directory:join(directory,"l"),control,environment:{},jobserver:pool,ready:async()=>true},async facts=>{db.query("insert into trace values(?,?,?)").run("single",pool.held(),facts.parallelism);void withRequestedIssuedResourceControlV1(facts.control,0,async()=>{await Bun.sleep(15);db.query("insert into trace values(?,?,?)").run("detached",pool.held(),facts.parallelism);detached=true;});});expect(detached).toBe(true);expect(pool.held()).toBe(0);await withNativeBuildStageCapacityV1({capacity:"cleanup",directory:join(directory,"l"),control,environment:{},jobserver:pool,ready:async()=>true},async facts=>{expect(facts.parallelism).toBe(0);expect(pool.held()).toBe(0);});const first=await pool.acquire(control.signal),whole=pool.acquireAll(control.signal);let entered=false;const next=withNativeBuildStageCapacityV1({capacity:"available",directory:join(directory,"l"),control,environment:{},jobserver:pool,ready:async()=>true},async facts=>{entered=true;db.query("insert into trace values(?,?,?)").run("fifo",pool.held(),facts.parallelism);});await control.yieldContinuation();expect(entered).toBe(false);first.release();const held=await whole;expect(entered).toBe(false);for(const slot of held)slot.release();await next;expect(entered).toBe(true);expect(pool.held()).toBe(0);});await verifyCompilerInputLifetimeV1(directory,control);const rows=db.query("select name,held,workers,held=workers as exact from trace order by name").all();expect(rows).toEqual([{name:"available",held:2,workers:2,exact:1},{name:"detached",held:1,workers:1,exact:1},{name:"fifo",held:2,workers:2,exact:1},{name:"single",held:1,workers:1,exact:1}]);}finally{pool.close();db.close();rmSync(directory,{recursive:true,force:true});}});},30000);
/** 🧭️ Checks the actual driver API and consumed domain plan independently from the slot model. */
test("neutral actual Native driver declares immutable stage quotas and separates retained input owners",async()=>{const{readFileSync}=await import("node:fs"),{join}=await import("node:path"),{default:ts}=await import("typescript"),path=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts"),source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true),stage=source.statements.find(node=>ts.isTypeAliasDeclaration(node)&&node.name.text==="NativeBuildStageV1"),context=source.statements.find(node=>ts.isTypeAliasDeclaration(node)&&node.name.text==="NativeBuildStageContextV1");if(!stage||!context)throw Error("Actual stage/context definitions required");expect(stage.getText(source)).toContain("capacity: NativeBuildStageCapacityV1");expect(stage.getText(source)).not.toContain("workerProtocol");expect(stage.getText(source)).not.toContain("finalizer");expect(context.getText(source)).toContain("parallelism: number");expect(context.getText(source)).not.toContain("widen");const text=source.getFullText();expect(text).toContain("withNativeBuildStageCapacityV1(");expect(text).toContain("planContinuations.start(");expect(text).toContain("withCompilerCapacityConsumptionV1(");expect(text).not.toContain("capacity?.release()");expect(text.match(/await finishNativeBuildChildV1\(/gu)?.length).toBe(3);const domain=readFileSync(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts"),"utf8");expect(domain).toContain('row.name==="optimize"?"parallel":row.name==="discard"?"cleanup":row.name==="model"||row.name==="complete"?"io":"single"');expect(domain).toContain("context.parallelism");expect(domain).not.toContain("context.widen(");});

/** 🤲️ Exercises the exact production CPU/consumer boundary against real kernel input and capacity guards. */
async function verifyCompilerInputLifetimeV1(directory:string,control:import("../../../../../🏗️build/🎟️capacity/🟦️.ts").CompilerAdmissionControl):Promise<void>{const{withCompilerCapacityConsumptionV1}=await import("../../../../../🏗️build/🎟️capacity/🪆️scope/🤲️consumption/🟦️.ts"),{CargoInputContinuationTransactionV1}=await import("../../../📥️inputs/🤲️continuations/🟦️.ts"),{withResourceLeases,resourceLeasePathV1}=await import("../../../../../🔒️leases/🟦️.ts"),{withRequestedIssuedResourceControlV1,requireIssuedResourceControlV1}=await import("../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts"),{captureOwnedCommandResultV1}=await import("../../../../../🎛️owned-execution/📥️capture/🟦️.ts"),{withCompilerCapacityScopeV1}=await import("../../../../../🏗️build/🎟️capacity/🟦️.ts"),{join}=await import("node:path"),{default:capacityPolicy}=await import("../../../../../🏗️build/🎟️capacity/🧬️schema/🔣️.json");const retained=new CargoInputContinuationTransactionV1(control),retainedOutput=new CargoInputContinuationTransactionV1(control),namespace=join(directory,"c"),input="test:retained-native-input",output="test:retained-native-output",cpu=resourceLeasePathV1(namespace,capacityPolicy.properties.resource.const),inputPath=resourceLeasePathV1(namespace,input),outputPath=resourceLeasePathV1(namespace,output),python=process.platform==="win32"?"python":"python3",probe=async(path:string)=>{const row=await captureOwnedCommandResultV1(python,["-c","import sqlite3,sys\nd=sqlite3.connect(sys.argv[1],timeout=0)\ntry:\n d.execute('begin exclusive');print('free');d.rollback()\nexcept sqlite3.OperationalError as e:\n if 'locked' not in str(e):raise\n print('busy')\nfinally:d.close()",path],process.cwd(),{control,output:{maximumBytes:4096,maximumLines:16}});expect(row.status,row.stderr).toBe(0);expect(row.signal).toBeNull();return row.stdout.trim()==="busy";};let observation={...fixture.lifetime,compileBusy:false,consumerFree:false,inputHeld:false,cpuRetired:false,reacquired:false,inputFree:false,outputHeld:false,outputFree:false,childJoined:false,consumerDrained:false,bytesExact:false};try{const result=await withCompilerCapacityConsumptionV1({request:{kind:"whole-host"},directory:namespace,control,environment:{}},async(_facts,cpuControl)=>{let inputControl:typeof control|undefined;await retained.start(consume=>withResourceLeases({directory:namespace,control,signal:control.signal,resources:[{resource:input,mode:"shared"}]},()=>withRequestedIssuedResourceControlV1(control,0,actual=>consume({control:actual,arguments:[],environment:{}}))),async actual=>{inputControl=actual.control;observation.compileBusy=await probe(cpu);});const dataPath=join(directory,"completed.json"),data=JSON.stringify({version:1,value:"exact-completed-bytes"});await withResourceLeases({directory:namespace,control:cpuControl,signal:cpuControl.signal,resources:[{resource:output,mode:"exclusive"}]},async()=>{const node=await captureOwnedCommandResultV1("node",["-e","const fs=require('node:fs'),crypto=require('node:crypto');fs.writeFileSync(process.argv[1],process.argv[2]);console.log(crypto.createHash('sha256').update(fs.readFileSync(process.argv[1])).digest('hex'))",dataPath,data],process.cwd(),{control:cpuControl,output:{maximumBytes:4096,maximumLines:16}});expect(node.status,node.stderr).toBe(0);expect(node.signal).toBeNull();const{createHash}=await import("node:crypto");observation.childJoined=node.stdout.trim()===createHash("sha256").update(data).digest("hex");});await retainedOutput.start(consume=>withResourceLeases({directory:namespace,control,signal:control.signal,resources:[{resource:output,mode:"shared"}]},()=>withRequestedIssuedResourceControlV1(control,0,actual=>consume({control:actual,arguments:[],environment:{}}))),async()=>{});return async()=>{if(!inputControl)throw Error("Actual retained input phase required");observation.consumerFree=!await probe(cpu);observation.inputHeld=await probe(inputPath);observation.outputHeld=await probe(outputPath);const{readFileSync}=await import("node:fs");observation.bytesExact=readFileSync(dataPath,"utf8")===data;await withRequestedIssuedResourceControlV1(inputControl,0,async actual=>{void withRequestedIssuedResourceControlV1(actual,0,async()=>{await actual.yieldContinuation();expect(await probe(cpu)).toBe(false);expect(await probe(inputPath)).toBe(true);expect(await probe(outputPath)).toBe(true);observation.consumerDrained=true;});});try{requireIssuedResourceControlV1(cpuControl);}catch{observation.cpuRetired=true;}await withCompilerCapacityScopeV1({directory:namespace,control:inputControl,environment:{},request:{kind:"exact",parallelism:1}},async(facts,actual)=>{observation.reacquired=facts.parallelism===1&&await probe(cpu);await actual.yieldContinuation();});return "completed";};});expect(result).toBe("completed");}finally{try{await retainedOutput.close();}finally{await retained.close();}}observation.outputFree=!await probe(outputPath);observation.inputFree=!await probe(inputPath);expect(new Ajv({strict:true}).validate(schema.definitions.CompilationLifetime,observation)).toBe(true);expect(observation).toEqual(fixture.lifetime);}

/** 🔓️ A driver nested in a retained writer frame (the component model publication) must retire its input owners before leaving the compile body when no consumer needs them, or the frame waits for an owner only its own exit closes. */
test("neutral actual Native driver retires its plan and pass input owners before leaving the compile body when no consumer or retention needs them",async()=>{const{readFileSync}=await import("node:fs"),{join}=await import("node:path"),squash=(source:string)=>source.replace(/\s+/gu,""),text=squash(readFileSync(join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts"),"utf8")),retire=squash("if(!options.consume&&options.retainCompilationBytes===undefined){await inputContinuations.close();await planContinuations.close();}"),at=text.indexOf(retire),returned=text.indexOf(squash("return completed;"),at);expect(at).toBeGreaterThan(0);expect(returned).toBeGreaterThan(at);expect(text.slice(at+retire.length,returned).trim()).toBe("");expect(text.indexOf(squash("await planContinuations.start("))).toBeLessThan(at);const stages=readFileSync(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts"),"utf8");expect(stages).toContain("withComponentModelPublicationV1({workspace:repoRoot");});

/** 🪢️ Holds a compiler writer across sibling model publication and compares the admitted order with SQLite. */
test("component model publication acquires product leases outside compiler writer custody", async () => {
 const {mkdtemp, rm} = await import("node:fs/promises");
 const {join} = await import("node:path");
 const {pathToFileURL} = await import("node:url");
 const {acquireResourceLease} = await import("../../../../../🔒️leases/🟦️.ts");
 const {withLeaseTaskV1} = await import("../../../../../🔒️leases/🧭️order/🟦️.ts");
 const {captureComponentProductLeaseTaskV1} = await import(pathToFileURL(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🔒️lease-task/🟦️.ts")).href);
 const output = hermeticScratchRootV1("native-build");
 if (!output) throw Error("Actual ticket diagnostics required");
 const directory = await mkdtemp(join(output, "model-"));
 const db = new Database(":memory:");
 db.exec("create table phases (name text primary key, held_rank integer not null, requested_rank integer not null)");
 const request = db.query("insert into phases values (?, ?, ?)");
 const signal = AbortSignal.timeout(10000);
 const acquire = (resource: string, mode: "shared" | "exclusive") => acquireResourceLease({directory,resource,mode,signal,timeoutMs:1500});
 const writer = "repo:compiler-writer:" + directory;
 const product = join(directory, "product");
 const artifact = "artifact:" + product;
 const capture = "artifact-capture:" + product;
 const priorOrder = process.env.SEMIO_LEASE_ORDER;
 process.env.SEMIO_LEASE_ORDER = "enforce";
 try {
  await withLeaseTaskV1(async () => {
   const productTask = captureComponentProductLeaseTaskV1();
   await withLeaseTaskV1(async () => {
    const outer = await acquire(writer, "shared");
    try {
     request.run("nested legacy publication", 7, 6);
     await expect(acquire(artifact,"exclusive")).rejects.toThrow(/lock order/i);
     await productTask(async () => {
      request.run("product scratch", 0, 6);
      const scratch = await acquire("artifact-scratch-private:" + directory, "exclusive");
      try {
       request.run("compiler source read", 6, 7);
       const read = await acquire(writer, "shared");
       read.release();
       request.run("product capture", 6, 6);
       const input = await acquire(capture, "exclusive");
       try {
        request.run("product publication", 6, 6);
        const destination = await acquire(artifact, "exclusive");
        destination.release();
       } finally { input.release(); }
      } finally { scratch.release(); }
     });
    } finally { outer.release(); }
   });
  });
  expect(db.query("select name from phases where held_rank > requested_rank order by name").all()).toEqual([{name:"nested legacy publication"}]);
 } finally {
  if (priorOrder === undefined) delete process.env.SEMIO_LEASE_ORDER;
  else process.env.SEMIO_LEASE_ORDER = priorOrder;
  db.close();
  await rm(directory,{recursive:true,force:true});
 }
});

/** 🌐️ Compares ordered browser reads and publication with the actual issued lease tasks. */
test("component browser publication reads vendor before its compiler writer and publishes after release", async () => {
 const {mkdtemp, readFile, rm} = await import("node:fs/promises");
 const {join} = await import("node:path");
 const {pathToFileURL} = await import("node:url");
 const {acquireResourceLease} = await import("../../../../../🔒️leases/🟦️.ts");
 const {withLeaseTaskV1} = await import("../../../../../🔒️leases/🧭️order/🟦️.ts");
 const plugin = join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
 const {captureComponentProductLeaseTaskV1} = await import(pathToFileURL(join(plugin,"📦️model/🔒️lease-task/🟦️.ts")).href);
 const output = hermeticScratchRootV1("native-build");
 if (!output) throw Error("Actual ticket diagnostics required");
 const directory = await mkdtemp(join(output,"browser-"));
 const db = new Database(":memory:");
 db.exec("create table phases (name text primary key, held_rank integer not null, requested_rank integer not null)");
 const request = db.query("insert into phases values (?, ?, ?)");
 const signal = AbortSignal.timeout(10000);
 const acquire = (resource:string,mode:"shared"|"exclusive")=>acquireResourceLease({directory,resource,mode,signal,timeoutMs:1500});
 const writer = "repo:compiler-writer:" + directory;
 const vendor = "artifact:" + join(directory,"vendor");
 const module = "artifact:" + join(directory,"module");
 const priorOrder = process.env.SEMIO_LEASE_ORDER;
 process.env.SEMIO_LEASE_ORDER = "enforce";
 try {
  await withLeaseTaskV1(async () => {
   const productTask = captureComponentProductLeaseTaskV1();
   await withLeaseTaskV1(async () => {
    const outer = await acquire(writer,"shared");
    try {
     request.run("nested legacy vendor",7,6);
     await expect(acquire(vendor,"shared")).rejects.toThrow(/lock order/i);
     await productTask(async () => {
      request.run("vendor reader",0,6);
      const reader = await acquire(vendor,"shared");
      try {
       request.run("private compiler phase",6,7);
       const copy = await acquire(writer,"shared");
       copy.release();
       request.run("module publication",6,6);
       const destination = await acquire(module,"exclusive");
       destination.release();
      } finally { reader.release(); }
     });
    } finally { outer.release(); }
   });
  });
  expect(db.query("select name from phases where held_rank > requested_rank order by name").all()).toEqual([{name:"nested legacy vendor"}]);
  const driver = await readFile(join(plugin,"🏗️build/🧩️driver-stages/🟦️.ts"),"utf8");
  expect(driver).toMatch(/withBrowserLeaseTask[^=]*=\s*\([^)]*\)\s*=>\s*withProductLeaseTask/);
  const stage = await readFile(join(plugin,"🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts"),"utf8");
  expect(stage).toMatch(/await withCompilerFiles\(sink\.control/);
 } finally {
  if (priorOrder === undefined) delete process.env.SEMIO_LEASE_ORDER;
  else process.env.SEMIO_LEASE_ORDER = priorOrder;
  db.close();
  await rm(directory,{recursive:true,force:true});
 }
});
