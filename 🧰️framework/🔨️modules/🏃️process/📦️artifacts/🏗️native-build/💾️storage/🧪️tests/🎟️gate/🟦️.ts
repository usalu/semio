import{expect}from"bun:test";
import{mkdtempSync}from"node:fs";
import{join}from"node:path";
import Ajv from"ajv";
import{defineTestAdapter,type AdapterContext}from"@semio-tech/framework/test/adapter";
import{runToolSyncV1}from"../../../../../🧰️tools/🏃️run/🟦️.ts";
import{acquireNativeStorageV1,ordinaryNativeStoragePortV1,requireNativeStorageReservationV1}from"../../🟦️.ts";
import{createScriptProcessEnvelope,createIssuedResourceControlV1,createRenewableIssuedResourceControlV1,createRequestedIssuedResourceControlV1,withRequestedIssuedResourceControlV1,withScriptProcessEnvelope}from"../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../🔒️leases/🎛️control/🟦️.ts";
import schema from"../../🧬️schema/🎟️gate.json";

type Relation={relation:string;expected:"accepted"|"refused";failure?:string};
type Corpus={version:1;cases:Relation[]};

const EDGES:readonly(readonly[string,string|null,number])[]=[["top",null,1],["issuer","top",1],["narrowed-child","issuer",1],["renewable-child","issuer",1],["grandchild","narrowed-child",1],["sibling","top",1],["unrelated-original-control",null,1],["retired-child","issuer",0]];

const LINEAGE_ORACLE=`import json,sqlite3,sys
db=sqlite3.connect(":memory:")
db.execute("create table edges(child text primary key,parent text)")
db.execute("create table live(id text primary key,live integer not null)")
payload=json.loads(sys.argv[1])
for child,parent,live in payload["edges"]:
    db.execute("insert into edges values(?,?)",(child,parent))
    db.execute("insert into live values(?,?)",(child,live))
out={}
for relation in payload["relations"]:
    name="top" if relation=="issuer-parent" else relation
    row=db.execute("with recursive up(id) as (select ?1 union select edges.parent from edges join up on edges.child=up.id where edges.parent is not null) select exists(select 1 from up where id='issuer'), (select live from live where id=?1)",(name,)).fetchone()
    out[relation]="accepted" if row[0] and row[1] else "refused"
print(json.dumps(out))`;

function corpusOf(ctx:AdapterContext):Corpus{
 const corpus=JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://🎟️gate/🔣️.json"))) as Corpus;
 expect(new Ajv({strict:true}).validate(schema,corpus)).toBe(true);
 return corpus;
}

function rowsOf(ctx:AdapterContext,expected:"accepted"|"refused"):Relation[]{
 return corpusOf(ctx).cases.filter(row=>row.expected===expected);
}

async function gate(ctx:AdapterContext,rows:readonly Relation[]):Promise<Record<string,string>>{
 const root=mkdtempSync(join(ctx.workDir,"gate-")),policy={version:1 as const,root,leaseDirectory:join(root,"leases"),capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100};
 const port={...ordinaryNativeStoragePortV1(),withOperation:<T>(actual:ResourceLeaseControl,run:(control:ResourceLeaseControl)=>Promise<T>)=>run(actual),withJournal:<T>(actual:ResourceLeaseControl,run:(control:ResourceLeaseControl)=>Promise<T>)=>run(actual),observe:async()=>({root,identity:"gate-fixture",maximumPhysicalBytes:100}),recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{}};
 const controls=new Map<string,ResourceLeaseControl>(),projection:Record<string,string>={};
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:gate",maximumElapsedMilliseconds:0},{fixture:"gate"},Date.now()),async original=>{
  const top=createIssuedResourceControlV1(original,"fixture:gate-top",600000),issuer=createRequestedIssuedResourceControlV1(top,500000),narrowed=createRequestedIssuedResourceControlV1(issuer,400000),renewable=createRenewableIssuedResourceControlV1(issuer,{idleMilliseconds:300000,maximumMilliseconds:450000},1),grandchild=createRequestedIssuedResourceControlV1(narrowed,300000),sibling=createRequestedIssuedResourceControlV1(top,400000),unrelated=createIssuedResourceControlV1(original,"fixture:gate-unrelated",350000);
  for(const[name,control]of Object.entries({"top":top,"issuer":issuer,"narrowed-child":narrowed,"renewable-child":renewable,"grandchild":grandchild,"sibling":sibling,"unrelated-original-control":unrelated}))controls.set(name,control);
  await withRequestedIssuedResourceControlV1(issuer,450000,async phase=>{controls.set("retired-child",phase);});
  controls.set("fabricated",Object.freeze({signal:new AbortController().signal,remainingMilliseconds:()=>1000,publish:async()=>{},yieldContinuation:async()=>{}}));
  const reservation=await acquireNativeStorageV1({policy,control:issuer,port,owner:"gate",kind:"compiler-workspace",bytes:10});
  for(const row of rows){
   const presented=controls.get(row.relation==="issuer-parent"?"top":row.relation)!;
   try{requireNativeStorageReservationV1(reservation,presented);projection[row.relation]="accepted";}catch(error){expect(String(error),JSON.stringify(row)).toContain(row.failure??"");projection[row.relation]="refused";}
   expect(projection[row.relation],JSON.stringify(row)).toBe(row.expected);
  }
 });
 return projection;
}

function lineage(rows:readonly Relation[]):Record<string,string>{
 const run=runToolSyncV1("python",["-I","-c",LINEAGE_ORACLE,JSON.stringify({edges:EDGES,relations:rows.map(row=>row.relation)})],{encoding:"utf8",caller:import.meta.url,timeout:20000});
 if(run.status!==0)throw Error("Python oracle failed: "+run.stderr.toString());
 return JSON.parse(run.stdout.toString());
}

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "issuer-and-live-descendants-present-the-reservation":{
  subject:async ctx=>({projection:await gate(ctx,rowsOf(ctx,"accepted"))}),
  oracle:async ctx=>({projection:lineage(rowsOf(ctx,"accepted"))}),
 },
 "every-other-control-is-refused":{
  subject:async ctx=>({projection:await gate(ctx,rowsOf(ctx,"refused"))}),
  oracle:async ctx=>({projection:lineage(rowsOf(ctx,"refused"))}),
 },
}});
