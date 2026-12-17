import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {acquireQueuedResourceLease,acquireResourceLease,captureResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl} from "../../../🟦️.ts";
import {acquireResourceLeaseNamespaceGuardV1,applyResourceLeaseNamespaceFenceV1,requireResourceLeaseNamespaceOpenV1,ResourceLeaseNamespacePendingErrorV1,type ResourceLeaseNamespaceFenceRequestV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("the machine-control fence linearizes competing requests and recovers only the original generation",async()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"},fixture)).toBe(true);
 const root=mkdtempSync(join(tmpdir(),"lease-fence-")),directory=join(root,"control"),partition=join(root,"partition"),volume=join(partition,"m"),namespace=join(volume,"data");
 mkdirSync(directory);mkdirSync(namespace,{recursive:true});
 const binding={directory,partition},resource="native-fixed-image:"+partition;
 const control:ResourceLeaseControl={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>Promise.resolve()};
 const withWriter=async<T>(body:(proof:ReturnType<typeof captureResourceLeaseWriterProofV1>)=>Promise<T>|T):Promise<T>=>{
  const writer=await acquireResourceLease({directory,resource,mode:"exclusive",timeoutMs:5000,signal:control.signal,control});
  try{return await body(captureResourceLeaseWriterProofV1(writer,directory,resource,control));}finally{writer.release();}
 };
 const apply=(request:ResourceLeaseNamespaceFenceRequestV1)=>withWriter(proof=>applyResourceLeaseNamespaceFenceV1(binding,request,proof,control));
 const db=new Database(join(root,"oracle.sqlite"));
 const peer=new Database(join(root,"oracle.sqlite"));
 db.exec("CREATE TABLE state (revision INTEGER, phase TEXT, transition TEXT); INSERT INTO state VALUES (0,'open','')");
 const step=`UPDATE state SET revision=revision+1,phase=?1,transition=?2 WHERE revision=?3 AND ?4
 AND ((?1='pending' AND phase='open') OR (?1='open' AND phase='pending' AND transition=?2)) RETURNING revision,phase`;
 const current="SELECT revision,phase,transition FROM state";
 try{
  requireResourceLeaseNamespaceOpenV1(binding);
  let rival:Promise<unknown>|undefined,reader:Promise<unknown>|undefined;
  const dataResource="fixture-held-before-fence";
  const retained=await acquireResourceLease({directory:namespace,resource:dataResource,mode:"exclusive",signal:control.signal,control});
  const cancel=new AbortController();
  const waiter=acquireQueuedResourceLease({directory:namespace,resource:dataResource,mode:"shared",owner:"fixture-egress",timeoutMs:5000,signal:cancel.signal}).catch(error=>error);
  const queue=resourceLeasePathV1(namespace,dataResource).replace(/\.sqlite$/u,".queue");
  const waiting=()=>lstatSync(queue,{throwIfNoEntry:false})!==undefined&&readdirSync(queue).some(ticket=>ticket.endsWith("-fixture-egress"));
  for(let turn=0;turn<200&&!waiting();turn++)await Bun.sleep(5);
  if(!waiting()){cancel.abort();retained.release();throw Error("Private queue claim was never published",{cause:await waiter});}
  const first=fixture[0]!,competing=fixture[1]!;
  await withWriter(async proof=>{
   db.exec("BEGIN IMMEDIATE");
   expect(()=>peer.exec("BEGIN IMMEDIATE")).toThrow("locked");
   rival=apply(competing.request as ResourceLeaseNamespaceFenceRequestV1).catch(error=>error);
   reader=acquireResourceLeaseNamespaceGuardV1(binding,()=>acquireResourceLease({directory,resource,mode:"shared",timeoutMs:5000,signal:control.signal,control})).catch(error=>error);
   const request=first.request as ResourceLeaseNamespaceFenceRequestV1;
   expect(db.query(step).get("pending",request.transition,request.expectedRevision,1)).toEqual({revision:1,phase:"pending"});
   const result=applyResourceLeaseNamespaceFenceV1(binding,request,proof,control);
   expect(result.revision).toBe(1);
   expect(()=>requireResourceLeaseNamespaceOpenV1(binding)).toThrow(ResourceLeaseNamespacePendingErrorV1);
   db.exec("COMMIT");
  });
  expect(await rival).toBeInstanceOf(Error);
  expect(await reader).toBeInstanceOf(ResourceLeaseNamespacePendingErrorV1);
  cancel.abort(new Error("Cancel existing private waiter"));
  expect(await waiter).toBeInstanceOf(Error);
  expect(waiting()).toBe(false);
  expect(()=>retained.release()).not.toThrow();
  expect(peer.query(step).get("pending",competing.request.transition,competing.request.expectedRevision,1)).toBeNull();

  for(const row of fixture.slice(2)){
   const request=row.request as ResourceLeaseNamespaceFenceRequestV1,phase=request.kind==="begin"?"pending":"open",same=row.physical==="current",before=peer.query<{revision:number;phase:string;transition:string},[]>(current).get()!;
   const changed=peer.query(step).get(phase,request.transition,request.expectedRevision,same?1:0);
   const replay=same&&before.phase===phase&&before.transition===request.transition&&before.revision===request.expectedRevision+1;
   expect(changed||replay?"accepted":"refused",row.id).toBe(row.outcome);
   if(!same){renameSync(namespace,namespace+".original");mkdirSync(namespace);}
   const outcome=await apply(request).catch(error=>error);
   if(!same){rmSync(namespace,{recursive:true});renameSync(namespace+".original",namespace);}
   expect(outcome instanceof Error?"refused":"accepted",row.id).toBe(row.outcome);
   if(!(outcome instanceof Error)){expect(outcome.revision,row.id).toBe(row.revision);expect(outcome.phase,row.id).toBe(row.phase);}
   if(row.phase==="pending")expect(()=>requireResourceLeaseNamespaceOpenV1(binding),row.id).toThrow("pending");
   else requireResourceLeaseNamespaceOpenV1(binding);
  }

  const name=readdirSync(directory).find(name=>name.startsWith("lease-fence-")&&name.endsWith(".json"))!,record=join(directory,name),pending=record+".next";
  const settled=JSON.parse(readFileSync(record,"utf8"));
  const request:ResourceLeaseNamespaceFenceRequestV1={version:1,kind:"reopen",expectedRevision:settled.revision,transition:settled.transition};
  writeFileSync(pending,JSON.stringify({...settled,revision:settled.revision+1,phase:"open"})+"\n");
  expect(()=>requireResourceLeaseNamespaceOpenV1(binding)).toThrow("pending");
  expect((await apply(request)).phase).toBe("open");
  expect(lstatSync(pending,{throwIfNoEntry:false})).toBeUndefined();
  requireResourceLeaseNamespaceOpenV1(binding);
  writeFileSync(pending,"{");
  expect(()=>requireResourceLeaseNamespaceOpenV1(binding)).toThrow("pending");
  await expect(apply(request)).rejects.toThrow();
  expect(readFileSync(pending,"utf8")).toBe("{");
 }finally{peer.close();db.close();rmSync(root,{recursive:true,force:true});}
});
