import {expect, test} from "bun:test";
import Ajv from "ajv";
import loanFixture from "../🧬️schema/🧫️fixture.json" with {type:"json"};
import schema from "../🧬️schema/🚶️steps.json" with {type:"json"};
import fixtures from "./🚶️steps.json" with {type:"json"};
import {SignedOriginalMediaOwner} from "../🟦️.ts";
import {SignedOriginalMediaTransfer} from "../crossing.ts";
const {instanceId}=loanFixture.loan;
if(instanceId!==0)throw new Error("signed original media fixture must name the actor root instance");
const loan={...loanFixture,loan:{...loanFixture.loan,instanceId}} as const;
const begin={phase:"begin" as const,extent:4097,name:"sample.png",mediaType:"image/png"};
const page0={phase:"page" as const,index:0,bytes:Array(4096).fill(3)};
const page1={phase:"page" as const,index:1,bytes:[7]};
const complete={phase:"complete" as const},cancel={phase:"cancel" as const};
const input=(frame:Parameters<SignedOriginalMediaTransfer["advance"]>[0]["frame"])=>({kind:"original-media" as const,issued:loan,frame});
const make=()=>{const child={};const owner=new SignedOriginalMediaOwner(loan.loan.documentId,()=>({child,bindingGeneration:1n,closed:false}));const transfer=new SignedOriginalMediaTransfer(owner);transfer.register(loan,4);return transfer;};
type Crossing=Parameters<Parameters<SignedOriginalMediaTransfer["advance"]>[1]>[0];
const identity=(crossing:Crossing)=>{
  if(crossing?.page){const {cursor}=crossing.page;return {owner:cursor.owner,seq:cursor.seq,kind:cursor.kind,extent:cursor.metadata,phase:"page",pageIndex:cursor.pageIndex};}
  const crossingEvent=crossing?.events[0];
  if(typeof crossingEvent!=="object"||crossingEvent===null||!("val" in crossingEvent))throw new Error("expected a signed original media control event");
  const event=crossingEvent.val as {owner:bigint;seq:bigint;kind:number;extent:number;control:{tag:string}};
  return {owner:event.owner,seq:event.seq,kind:event.kind,extent:event.extent,phase:event.control.tag,pageIndex:null};
};
const guest=(results:string[],commit?:{operation:bigint;revision:bigint})=>{
  const crossings:Crossing[]=[];
  const step=async(crossing:Crossing,observe:(ingress:unknown)=>void)=>{crossings.push(crossing);if(!crossing)return;const result=results.shift()??"accepted";observe({kind:1,originalMediaAck:{loan:loan.loan,...identity(crossing),...(commit&&identity(crossing).phase==="complete"?{commit}:{}),result}});};
  return {crossings,step};
};
test("closed step fixture is independently validated",()=>{const check=new Ajv({strict:false}).compile(schema);for(const row of fixtures)expect(check(row)).toBe(true);expect(check({...fixtures[1],bytes:[256]})).toBe(false);expect(check({kind:"begin",name:"x",mediaType:"a/b",byteLength:1})).toBe(false);});
test("one exact pending step advances only after acknowledgement and enforces page extent",async()=>{
  const transfer=make(),{crossings,step}=guest([]);
  await expect(transfer.advance(input(page0),step)).rejects.toThrow("signed-original-media.missing-begin");
  expect((await transfer.advance(input(begin),step)).receipt).toEqual({operationId:loan.loan.operationId,phase:"begin",result:"accepted"});
  await expect(transfer.advance(input(page1),step)).rejects.toThrow("signed-original-media.page-order");
  await expect(transfer.advance(input({...page0,bytes:[1]}),step)).rejects.toThrow("signed-original-media.page-order");
  await expect(transfer.advance(input(complete),step)).rejects.toThrow("signed-original-media.incomplete");
  expect((await transfer.advance(input(page0),step)).receipt).toMatchObject({phase:"page",pageIndex:0,result:"accepted"});
  expect((await transfer.advance(input(page1),step)).receipt).toMatchObject({phase:"page",pageIndex:1,result:"accepted"});
  expect((await transfer.advance(input(complete),step)).commit).toBeNull();
  expect(crossings.map(crossing=>identity(crossing).phase)).toEqual(["begin","page","page","complete"]);
  expect((crossings.at(-1)?.events[0] as any).val.control).toEqual({tag:"complete",val:{preview:false}});
  expect(crossings.every(crossing=>identity(crossing).extent===4097)).toBe(true);
  await expect(transfer.advance(input(begin),step)).rejects.toThrow("signed-original-media.stale-owner");
});
test("a retry result offers the same crossing again and a completion carries its exact commit",async()=>{
  const transfer=make(),{crossings,step}=guest(["retry","accepted","accepted","accepted","accepted"],{operation:8n,revision:9n});
  await transfer.advance(input(begin),step);
  expect(crossings).toHaveLength(2);
  await transfer.advance(input(page0),step);await transfer.advance(input(page1),step);
  const completion=await transfer.advance(input(complete),step);
  expect(completion.commit).toEqual({operation:"8",revision:"9"});
});
test("cancellation retires the exact loan on its terminal receipt",async()=>{
  const transfer=make(),{crossings,step}=guest([]);
  await transfer.advance(input(begin),step);
  await expect(transfer.advance({...input(cancel),issued:{...loan,loan:{...loan.loan,documentId:"foreign"}}},step)).rejects.toThrow();
  expect((await transfer.advance(input(cancel),step)).receipt).toMatchObject({phase:"cancel",result:"accepted"});
  expect(identity(crossings.at(-1)!).extent).toBe(4097);
  await expect(transfer.advance(input(cancel),step)).rejects.toThrow("signed-original-media.stale-owner");
});
test("a guest receipt for a foreign identity or page is rejected",async()=>{
  const transfer=make();
  await transfer.advance(input(begin),guest([]).step);
  const foreign=async(crossing:Crossing,observe:(ingress:unknown)=>void)=>{observe({kind:1,originalMediaAck:{loan:loan.loan,...identity(crossing),seq:99n,result:"accepted"}});};
  await expect(transfer.advance(input(page0),foreign)).rejects.toThrow("signed-original-media.foreign-ack");
});
test("binding change during guest crossing rejects the receipt",async()=>{
  const child={};let bindingGeneration=1n;
  const owner=new SignedOriginalMediaOwner(loan.loan.documentId,()=>({child,bindingGeneration,closed:false}));
  const transfer=new SignedOriginalMediaTransfer(owner);transfer.register(loan,4);
  const step=guest([]).step;
  await expect(transfer.advance(input(begin),async(crossing,observe)=>{await step(crossing,observe);bindingGeneration=2n;})).rejects.toThrow("signed-original-media.stale-owner");
  await expect(transfer.advance(input(begin),step)).rejects.toThrow("signed-original-media.stale-owner");
});

test("returns each owned preview immediately before the terminal commit",async()=>{
 const transfer=make(),base=guest([]);await transfer.advance(input(begin),base.step);await transfer.advance(input(page0),base.step);await transfer.advance(input(page1),base.step);
 let calls=0;const pages=[{extent:4097,offset:0,bytes:new Uint8Array(4096)},{extent:4097,offset:4096,bytes:new Uint8Array([9])}];
 const opted={phase:"complete" as const,preview:true as const};
 const step=async(crossing:Crossing,observe:(ingress:unknown)=>void)=>{calls++;expect((crossing?.events[0] as any).val.control).toEqual({tag:"complete",val:{preview:true}});observe({kind:1,originalMediaAck:{loan:loan.loan,...identity(crossing),result:"pending",preview:pages.shift()}})};
 const first=await transfer.advance(input(opted),step);expect(calls).toBe(1);expect(first.receipt).toMatchObject({result:"pending",preview:{extent:4097,offset:0}});expect(first.commit).toBeNull();
 const second=await transfer.advance(input(opted),step);expect(calls).toBe(2);expect(second.receipt).toMatchObject({result:"pending",preview:{extent:4097,offset:4096,bytes:[9]}});
 expect((await transfer.advance(input(opted),guest([],{operation:8n,revision:9n}).step)).commit).toEqual({operation:"8",revision:"9"});
});

test("refuses an unnegotiated or foreign preview and cannot change a pending offer",async()=>{
 const transfer=make(),base=guest([]);await transfer.advance(input(begin),base.step);await transfer.advance(input(page0),base.step);await transfer.advance(input(page1),base.step);
 const preview={extent:1,offset:0,bytes:new Uint8Array([1])};
 const offered=async(crossing:Crossing,observe:(ingress:unknown)=>void)=>observe({kind:1,originalMediaAck:{loan:loan.loan,...identity(crossing),result:"pending",preview}});
 await expect(transfer.advance(input(complete),offered)).rejects.toThrow("signed-original-media.preview-not-negotiated");
 await expect(transfer.advance(input({phase:"complete",preview:true}),offered)).rejects.toThrow("signed-original-media.pending-frame");
 const foreign=make();await foreign.advance(input(begin),base.step);await foreign.advance(input(page0),base.step);await foreign.advance(input(page1),base.step);
 await expect(foreign.advance(input({phase:"complete",preview:true}),async(crossing,observe)=>observe({kind:1,originalMediaAck:{loan:{...loan.loan,baseRevision:"f".repeat(64)},...identity(crossing),result:"pending",preview}}))).rejects.toThrow("signed-original-media.foreign-ack");
});

test("an activation change during a preview turn suppresses its page",async()=>{
 const child={};let bindingGeneration=1n;const owner=new SignedOriginalMediaOwner(loan.loan.documentId,()=>({child,bindingGeneration,closed:false}));
 const transfer=new SignedOriginalMediaTransfer(owner);transfer.register(loan,4);const base=guest([]);
 await transfer.advance(input(begin),base.step);await transfer.advance(input(page0),base.step);await transfer.advance(input(page1),base.step);
 await expect(transfer.advance(input({phase:"complete",preview:true}),async(crossing,observe)=>{
   observe({kind:1,originalMediaAck:{loan:loan.loan,...identity(crossing),result:"pending",preview:{extent:1,offset:0,bytes:new Uint8Array([9])}}});bindingGeneration=2n;
 })).rejects.toThrow("signed-original-media.stale-owner");
});

test("preview polling reoffers the exact complete owner until a page is delivered",async()=>{
 const transfer=make(),base=guest([]);await transfer.advance(input(begin),base.step);await transfer.advance(input(page0),base.step);await transfer.advance(input(page1),base.step);
 const seen:Crossing[]=[];const step=async(crossing:Crossing,observe:(ingress:unknown)=>void)=>{seen.push(crossing);expect(crossing).toBeDefined();const receipt={loan:loan.loan,...identity(crossing),result:"pending"};observe({kind:1,originalMediaAck:seen.length===1?receipt:{...receipt,preview:{extent:1,offset:0,bytes:new Uint8Array([5])}}});};
 const result=await transfer.advance(input({phase:"complete",preview:true}),step);expect(seen).toHaveLength(2);expect(identity(seen[0])).toEqual(identity(seen[1]));expect(result.receipt).toMatchObject({result:"pending",preview:{extent:1,offset:0,bytes:[5]}});
});

test("pending preview can be declined once without reopening or changing the completion owner", async () => {
  const transfer = make();
  const admitted = guest([]);
  for (const frame of [begin, page0, page1]) await transfer.advance(input(frame), admitted.step);
  const opted = input({ phase: "complete", preview: true });
  const negotiate = async (crossing: Crossing, observe: (ingress: unknown) => void) => {
    observe({ kind: 1, originalMediaAck: {
      loan: loan.loan, ...identity(crossing), result: "pending",
      preview: { extent: 4097, offset: 0, bytes: new Uint8Array(4096) },
    } });
  };
  expect((await transfer.advance(opted, negotiate)).receipt.preview?.offset).toBe(0);
  await expect(transfer.advance({ ...input(complete), issued: {
    ...loan, loan: { ...loan.loan, documentId: "foreign" },
  } }, admitted.step)).rejects.toThrow();

  const waiting = guest(Array(16).fill("pending"));
  expect((await transfer.advance(input(complete), waiting.step)).receipt.result).toBe("pending");
  const [decline] = waiting.crossings.filter((crossing): crossing is NonNullable<Crossing> => crossing !== undefined);
  const event = decline?.events[0];
  expect(event).toMatchObject({ val: { control: { tag: "complete", val: { preview: false } } } });
  expect(identity(decline)).toMatchObject({ seq: 4n, phase: "complete", extent: 4097 });
  await expect(transfer.advance(opted, admitted.step)).rejects.toThrow("signed-original-media.pending-frame");

  const completed = guest([], { operation: 8n, revision: 9n });
  expect((await transfer.advance(input(complete), completed.step)).commit).toEqual({ operation: "8", revision: "9" });
});

