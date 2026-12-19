import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import {acquireResourceLease,captureResourceLeaseWriterProofV1} from "../../../../../../../🔒️leases/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../../🧭️routing/🟦️.ts";
import {appendHostCommitmentJournalV1,hostCommitmentLedgerResourceV1} from "../📤️publication.ts";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
declareBuildTestEnvelopeV1({owner:"test:apfs-host-commitment",maximumElapsedMilliseconds:30000,capabilities:{}});
import {projectHostCommitmentJournalV1,type HostCommitmentEventV1} from "../🟦️.ts";

test("APFS commitment replay retains interrupted work and releases only exact backing identities",()=>{
 const db=new Database(":memory:"), validate=new Ajv({strict:true}).compile(schema);
 try{
  for(const sample of fixture.cases){
   const journal={version:1,containerUuid:fixture.containerUuid,events:sample.events};
   expect(validate(journal),sample.name).toBe(true);
   const project=()=>projectHostCommitmentJournalV1(journal,fixture.containerUuid);
   if("invalid" in sample){expect(project,sample.name).toThrow();continue;}
   const source=JSON.stringify(sample.events);
   const oracle=db.query("WITH events AS (SELECT json_extract(value,'$.type') AS kind,json_extract(value,'$.id') AS id,json_extract(value,'$.bytes') AS bytes FROM json_each(?)) SELECT id,bytes FROM events WHERE kind='reserved' AND id NOT IN(SELECT id FROM events WHERE kind='released')").all(source) as {id:string;bytes:number}[];
   const actual=project();
   expect(actual.rows.map(row=>row.id),sample.name).toEqual(sample.ids);
   expect(actual.rows.map(({id,bytes})=>({id,bytes})),sample.name).toEqual(oracle);
   expect(actual.heldBytes,sample.name).toBe(sample.heldBytes);
   const unbound=db.query("WITH events AS (SELECT json_extract(value,'$.type') AS kind,json_extract(value,'$.id') AS id,json_extract(value,'$.bytes') AS bytes FROM json_each(?)) SELECT coalesce(sum(min(bytes,4294967296)),0) AS held FROM events WHERE kind='reserved' AND id NOT IN(SELECT id FROM events WHERE kind IN('released','bound'))").get(source) as {held:number};
   expect(actual.heldBytes,sample.name).toBe(unbound.held);
  }
  expect(()=>projectHostCommitmentJournalV1({version:1,containerUuid:fixture.containerUuid,events:[]},"99999999-9999-9999-9999-999999999999")).toThrow("Exact APFS commitment container");
 }finally{db.close();}
});

test("exclusive journal publication preserves the exact durable snapshot",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"apfs-commitment-")));
 const event=fixture.cases[0]!.events[0] as HostCommitmentEventV1;
 const containerUuid=fixture.containerUuid,resource=hostCommitmentLedgerResourceV1(containerUuid);
 const snapshot=join(directory,containerUuid+".json");
 try{
  await withBuildTestInvocationV1(async original=>{
   const control=createIssuedResourceControlV1(original,"host-ledger-test",0),lease=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,control});
   const writer=captureResourceLeaseWriterProofV1(lease,directory,resource,control);
   try{
    const draft={directory,containerUuid,writer,control,event},GiB=2**30;
    expect(()=>appendHostCommitmentJournalV1(draft)).toThrow("host capacity sample");
    expect(existsSync(snapshot)).toBe(false);
    expect(()=>appendHostCommitmentJournalV1({...draft,measure:()=>({containerUuid,volumeBytes:230*GiB,availableBytes:24*GiB,minimumFreeBytes:24*GiB})})).toThrow("exceed free space");
    expect(existsSync(snapshot)).toBe(false);
    const measure=()=>({containerUuid,volumeBytes:230*GiB,availableBytes:60*GiB,minimumFreeBytes:24*GiB}),input={...draft,measure};
    expect(appendHostCommitmentJournalV1(input).heldBytes).toBe(4096);
    const held=readFileSync(snapshot,"utf8");
    expect(()=>appendHostCommitmentJournalV1(input)).toThrow("Distinct finite host commitment");
    expect(readFileSync(snapshot,"utf8")).toBe(held);
    expect(existsSync(snapshot+".next")).toBe(false);
   }finally{await lease.release();}
   expect(()=>appendHostCommitmentJournalV1({directory,containerUuid,writer,control,event})).toThrow();
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});
