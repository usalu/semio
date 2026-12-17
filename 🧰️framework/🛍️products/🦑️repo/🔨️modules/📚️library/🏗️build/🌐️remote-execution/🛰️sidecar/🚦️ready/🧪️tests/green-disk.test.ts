import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readyBackgroundDiskDeferredV1}from"../disk-warden.ts";
import{runReadyV1,emptyReadyStateV1,type ReadyPortsV1}from"../🟦️.ts";
import rows from"./green-disk.json"with{type:"json"};

test("only optional Green or workspace work defers for a hard enforced host watermark",()=>{
 const db=new Database(":memory:"),query=db.query("SELECT (?1 OR ?10) AND ?2 AND ?3 AND ?4 AND ?5 AND NOT ?6 AND ?7='enforce' AND ?8 AND ?9='hard' AS defer");
 try{for(const row of rows){const actual=readyBackgroundDiskDeferredV1(row),oracle=query.get(+row.green,+row.marker,+row.repo,+row.generation,+row.prior,+row.inflight,row.mode,+row.enabled,row.level,+row.workspace) as {defer:number};expect(actual).toBe(row.defer);expect(actual).toBe(Boolean(oracle.defer));}}finally{db.close();}
});


test("the readiness loop defers a stale Green stage until the host hard watermark clears",async()=>{
 for(const fresh of [false,true])for(const workspace of [false,true]){
 const abort=new AbortController();let now=1000000000,waits=0,starts=0,level="hard";
 const selected=workspace?"workspace":"repo-mcp";
 const state={...emptyReadyStateV1(),readyMs:now-(fresh?100:700000000),stages:{native:{digest:"native",doneMs:fresh?now-100:1},...fresh?{[selected]:{digest:"old",doneMs:now-100,generation:"a".repeat(64)}}:{}}};
 const stages=[{name:"native",kind:"bootstrap",arguments:[],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false},{name:selected,kind:"repo",arguments:[],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false,installsBinary:!workspace,greenSource:!workspace}];
 const ports={server:false,now:()=>now,jitter:0,cores:4,stages,digests:async()=>({digest:"overall",stages:[{name:"native",digest:"native"},{name:selected,digest:"new"}]}),state:{read:()=>state,write:()=>{}},marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,generation:()=>"a".repeat(64),human:()=>false,memory:()=>({ok:true,availableMegabytes:8192}),diskWarden:()=>({mode:"enforce",enabled:true,level,volume:{partition:"host",freeBytes:8*1048576},floor:{lookaheadBytes:2*1048576}}),lease:{peek:()=>"free",acquire:()=>"own",renew:()=>{},release:()=>{}},status:{update:(value:{refusal?:{code:string}})=>{if(value.refusal?.code==="disk-warden-hard")waits++;}},sleep:async()=>{now+=60000;level="ok";},say:()=>{},run:async()=>{starts++;abort.abort();return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:null,tail:[]};}};
 await runReadyV1(ports as unknown as ReadyPortsV1,abort.signal);
 expect(waits).toBe(1);expect(starts).toBe(1);expect(now).toBe(1000060000);
 }
});
