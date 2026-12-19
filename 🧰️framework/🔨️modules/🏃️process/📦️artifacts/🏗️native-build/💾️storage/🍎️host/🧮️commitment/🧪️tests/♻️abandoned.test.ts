import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import {acquireResourceLease,captureResourceLeaseWriterProofV1} from "../../../../../../🔒️leases/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../🧭️routing/🟦️.ts";
import {appendHostCommitmentJournalV1,hostCommitmentLedgerResourceV1,readHostCommitmentJournalV1} from "../../../🍎️image/🧮️commitment/🌍️host-ledger/📤️publication.ts";
import {hostCommitmentTargetResourceV1,reapAbandonedHostCommitmentsV1} from "../♻️abandoned.ts";
import fixture from "./♻️abandoned.json" with {type:"json"};
declareBuildTestEnvelopeV1({owner:"test:apfs-host-commitment-abandoned",maximumElapsedMilliseconds:60000,capabilities:{}});

const GiB=2**30,hex=(character:string)=>character.repeat(64);

test("a reservation is released exactly when no process holds its target, matching a SQLite model",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"apfs-abandoned-"))),{containerUuid,own}=fixture,resource=hostCommitmentLedgerResourceV1(containerUuid),db=new Database(":memory:");
 try{
  await withBuildTestInvocationV1(async original=>{
   const control=createIssuedResourceControlV1(original,"host-abandoned-test",0),ledger=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,control});
   const holders=[] as {release:()=>void}[];
   try{
    const writer=captureResourceLeaseWriterProofV1(ledger,directory,resource,control),measure=()=>({containerUuid,volumeBytes:230*GiB,availableBytes:200*GiB,minimumFreeBytes:24*GiB});
    let state;
    for(const [index,row] of fixture.rows.entries()){
     const id=hex(String(index+1));
     appendHostCommitmentJournalV1({directory,containerUuid,writer,control,event:{type:"reserved",id,target:row.target,bytes:row.bytes},measure});
     if(row.bound)state=appendHostCommitmentJournalV1({directory,containerUuid,writer,control,event:{type:"bound",id,backing:hex("b")}});
     if(row.held)holders.push(await acquireResourceLease({directory,resource:hostCommitmentTargetResourceV1(containerUuid,row.target),mode:"exclusive",signal:control.signal,control}));
    }
    state=readHostCommitmentJournalV1({directory,containerUuid,writer,control});
    const after=await reapAbandonedHostCommitmentsV1({directory,containerUuid,writer,control,state,own});
    db.run("create table ledger(name text,target text,bytes integer,bound integer,held integer)");
    for(const row of fixture.rows)db.query("insert into ledger values(?,?,?,?,?)").run(row.name,row.target,row.bytes,Number(row.bound),Number(row.held));
    const model=db.query("select name from ledger where bound=1 or held=1 or (target=?1 and bytes=?2) order by name").all(own.target,own.bytes).map((row:any)=>row.name).sort();
    const kept=fixture.rows.filter(row=>row.kept).map(row=>row.name).sort();
    expect(model).toEqual(kept);
    expect(after.rows.map(row=>row.target).sort()).toEqual(fixture.rows.filter(row=>row.kept).map(row=>row.target).sort());
    expect(readHostCommitmentJournalV1({directory,containerUuid,writer,control}).rows.length).toBe(kept.length);
    expect(after.heldBytes).toBe(fixture.rows.filter(row=>row.kept&&!row.bound).reduce((sum,row)=>sum+row.bytes,0));
    const again=await reapAbandonedHostCommitmentsV1({directory,containerUuid,writer,control,state:after,own});
    expect(again.rows).toEqual(after.rows);
    const resized=await reapAbandonedHostCommitmentsV1({directory,containerUuid,writer,control,state:after,own:{target:own.target,bytes:own.bytes*2}});
    expect(resized.rows.some(row=>row.target===own.target)).toBe(false);
   }finally{for(const holder of holders)await holder.release();await ledger.release();}
  });
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test("the bound row of the own target is released only when its target is proven absent, so a retired bound leftover never blocks the retry",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"apfs-abandoned-"))),{containerUuid,own}=fixture,resource=hostCommitmentLedgerResourceV1(containerUuid);
 try{
  await withBuildTestInvocationV1(async original=>{
   const control=createIssuedResourceControlV1(original,"host-abandoned-own-bound-test",0),ledger=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,control});
   try{
    const writer=captureResourceLeaseWriterProofV1(ledger,directory,resource,control),measure=()=>({containerUuid,volumeBytes:230*GiB,availableBytes:200*GiB,minimumFreeBytes:24*GiB}),id=hex("1");
    appendHostCommitmentJournalV1({directory,containerUuid,writer,control,event:{type:"reserved",id,target:own.target,bytes:own.bytes},measure});
    const bound=appendHostCommitmentJournalV1({directory,containerUuid,writer,control,event:{type:"bound",id,backing:hex("b")}});
    const kept=await reapAbandonedHostCommitmentsV1({directory,containerUuid,writer,control,state:bound,own});
    expect(kept.rows.map(row=>row.id)).toEqual([id]);
    const released=await reapAbandonedHostCommitmentsV1({directory,containerUuid,writer,control,state:kept,own:{...own,absent:true}});
    expect(released.rows).toEqual([]);
    expect(readHostCommitmentJournalV1({directory,containerUuid,writer,control}).rows).toEqual([]);
   }finally{await ledger.release();}
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});
