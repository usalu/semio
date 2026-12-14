const assert=require("node:assert/strict"),fs=require("node:fs"),path=require("node:path"),{pathToFileURL}=require("node:url"),{createHash}=require("node:crypto"),{DatabaseSync}=require("node:sqlite");
const source="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission",load=relative=>import(pathToFileURL(path.resolve(source,relative)).href),read=relative=>JSON.parse(fs.readFileSync(path.resolve(source,relative),"utf8"));
async function physicalDiscovery(fixture,probe,load,control){
 const {recheckCargoSourceDiscoveryV1:recheck}=await load("🔎️probes/👁️recheck/🟦️.ts");
 const parent=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated";
 const root=fs.mkdtempSync(path.join(fs.realpathSync(parent),"probe-"));
 try{
  for(const [index,row] of fixture.cases.entries()){
   const file=path.join(root,String(index)),[original,current]=row.contents;
   if(current!==null)fs.writeFileSync(file,current);
   const result=recheck([probe(file,original===null?null:Buffer.from(original))],()=>root,control);
   if(row.refuses)await assert.rejects(result,{operation:"snapshot"});else await result;
  }
  const missingNested=path.join(root,"missing","module.rs");
  await recheck([probe(missingNested,null)],()=>root,control);
  const appearedDirectory=path.join(root,"directory");fs.mkdirSync(appearedDirectory);
  await assert.rejects(recheck([probe(appearedDirectory,null)],()=>root,control));
  const abort=new AbortController(),reason=Error("client cancelled");abort.abort(reason);
  await assert.rejects(recheck([],()=>root,{...control,signal:abort.signal}),error=>error===reason);
 } finally{fs.rmSync(root,{recursive:true});}
}
(async()=>{
 const [{cargoSourceDiscoveryProbeV1:probe,retainCargoSourceDiscoveryProbesV1:retain},{admitCargoSourceBoundariesV1:admit},{readCargoCompilationGraphV1:graphOf}]=await Promise.all([load("🔎️probes/🟦️.ts"),load("🟦️.ts"),load("../../🕸️units/🟦️.ts")]);
 const fixture=read("🔎️probes/🧪️tests/🔣️.json"),db=new DatabaseSync(":memory:");try{
  const oracle=db.prepare("select ?1 is not ?2 as refuses, case when ?1 is null then 'absent' else 'file' end as kind");
  for(const row of fixture.cases){
   const expected=oracle.get({"1":row.contents[0],"2":row.contents[1]});
   assert.deepEqual({...expected},{kind:row.kind,refuses:Number(row.refuses)},row.id);
   const facts=new Map(),history=row.contents.map(content=>probe("/workspace/src/optional.rs",content===null?null:Buffer.from(content)));
   if(row.refuses)assert.throws(()=>retain(facts,history));else retain(facts,history);
   assert.deepEqual([...facts.values()],[history[0]],row.id);
  }
 }finally{db.close();}
 const fixtureGraph=read("../../🕸️units/🧪️tests/🧫️fixtures/🔣️.json"),raw=fixtureGraph.cases[fixtureGraph.identicalUnits.case].units[fixtureGraph.identicalUnits.unit];
 const root=path.resolve("/repo"),graph=()=>graphOf({version:1,units:Array.from({length:2},()=>({...structuredClone(raw),dependencies:[]})),roots:[0,1]},fixtureGraph.metadata,root);
 const full=graph(),entry=full.units[0].entry,directory=path.dirname(entry),moduleFile=path.join(directory,"shared.rs"),absent=path.join(directory,"shared","mod.rs");
 const entryBytes=Buffer.from("mod shared;"),moduleBytes=Buffer.from("pub fn f() {}"),reads=[],progress=[],memory=new Map();
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish(e){progress.push(e);},async yieldContinuation(){}};
 const policy={version:1,maxSourceBytes:4096,maxSourceFiles:8,maxActiveLines:100},port={async recheck(){},async cfg(){return [];},async read(p){reads.push(p);return p===entry?entryBytes:p===moduleFile?moduleBytes:null;}};
 const memo={recall:unit=>memory.get(unit.id),remember:(unit,_policy,result)=>memory.set(unit.id,result)};
 const cold=await admit(full,root,policy,control,port,memo);
 assert.deepEqual(reads,[entry,moduleFile,absent,moduleFile]);
 assert.deepEqual(cold.find(row=>row.path===absent),{path:absent,kind:"absent"});
 assert.deepEqual(cold.find(row=>row.path===moduleFile),{path:moduleFile,kind:"file",digest:createHash("sha256").update(moduleBytes).digest("hex"),bytes:moduleBytes.length});
 assert.equal(memory.size,2);
 assert.equal(new Set([...memory.values()].map(row=>row.startedMs)).size,1);
 reads.length=0;
 const recalled=await admit(graph(),root,policy,control,port,memo);
 assert.deepEqual(recalled,cold);
 assert.deepEqual(reads,[]);
 assert(progress.length>=8);
 await physicalDiscovery(fixture,probe,load,control);
 console.log(JSON.stringify({fixtureRows:fixture.cases.length,coldProbes:cold.length,sharedClosures:memory.size,recallReads:reads.length}));
})().catch(error=>{console.error(error);process.exitCode=1;});
