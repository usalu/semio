/** 🧮️ Escrow receipts conserve issuer authority and reject replay. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import law from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import snapshotSchema from "../🧬️schema/snapshot.json" with {type:"json"};
import {applyEscrowDebit,decodeEscrowSnapshot,escrowDebitJournalSource,EscrowDebitJournal} from "../🟦️.ts";

const amount=(copy:number)=>({items:0,copy,work:0,release:0,capacity:0});
const row=(values:Partial<any>={})=>({source:law.source,destination:law.destination,extent:"0",serial:law.serial,originEpoch:law.epoch,status:2,held:amount(law.held),redeemed:amount(law.redeemed),released:amount(law.released),...values});
const snapshot=(revision:number,acknowledged:number,rows:any[])=>({source:law.source,revision:String(revision),acknowledged:String(acknowledged),rows});
const receive=(journal:any,epoch:string,physical:any,evidence:any)=>{const {remaining,...receipt}=journal.receiveFunded(epoch,physical,evidence,amount(50000),amount(100000));return receipt};
test("same callback claim and redemption use the issued scope",()=>{
 expect(new Ajv({strict:true}).compile(schema)(law)).toBe(true);
 expect(new Ajv({strict:true}).compile(snapshotSchema)(snapshot(1,0,[row()]))).toBe(true);
 const db=new Database(":memory:");try{expect(db.query("select ?1-?2 as fresh, ?3-?1 as remaining, 5203-(?1-?2) as preissuedRemaining").get(law.physical,law.redeemed,law.grant)).toEqual({fresh:law.fresh,remaining:law.remaining,preissuedRemaining:167});}finally{db.close()}
 const journal=new EscrowDebitJournal();journal.issue(law.epoch,amount(law.grant));
 expect(receive(journal,law.epoch,amount(law.physical),snapshot(1,0,[row()]))).toEqual({fresh:amount(law.fresh),held:amount(0),debit:amount(law.physical)});
 expect(()=>receive(journal,law.epoch,amount(0),snapshot(1,0,[row()]))).toThrow();
});
test("live holds, release, identity, missing rows and zero receipts",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(6000));
 const live=row({status:1,redeemed:amount(0),released:amount(0)});
 expect(receive(journal,"1",amount(100),snapshot(1,0,[live]))).toEqual({fresh:amount(100),held:amount(736),debit:amount(836)});
 journal.issue("2",amount(6000));
 expect(()=>receive(journal,"2",amount(0),snapshot(3,1,[live]))).toThrow();
 expect(()=>receive(journal,"2",amount(0),{...snapshot(2,1,[live]),source:["9","2","3"]})).toThrow();
 expect(()=>receive(journal,"2",amount(0),snapshot(2,1,[]))).toThrow();
 expect(()=>receive(journal,"2",amount(0),snapshot(2,1,[{...live,destination:"5"}]))).toThrow();
 expect(()=>receive(journal,"2",amount(0),snapshot(2,1,[live,live]))).toThrow();
 const released={...live,status:2,released:amount(736)};
 expect(receive(journal,"2",amount(0),snapshot(2,1,[released]))).toEqual({fresh:amount(0),held:amount(0),debit:amount(-736)});
 journal.issue("3",amount(6000));expect(receive(journal,"3",amount(0),snapshot(3,2,[]))).toEqual({fresh:amount(0),held:amount(0),debit:amount(0)});
});
test("zero reservation receipt preserves physical fresh spend",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(100));expect(receive(journal,"1",amount(75),snapshot(1,0,[]))).toEqual({fresh:amount(75),held:amount(0),debit:amount(75)});
});
test("preissued redemption spends fresh stock only once",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(1000));const live=row({status:1,redeemed:amount(0)});receive(journal,"1",amount(0),snapshot(1,0,[live]));
 journal.issue("2",amount(5203));const result=journal.receiveFunded("2",amount(law.physical),snapshot(2,1,[row()]),amount(5203),amount(5203));expect(result).toEqual({fresh:amount(law.fresh),held:amount(0),debit:amount(law.fresh),remaining:amount(167)});
});
test("issuer stock applies verified debits and bounded refunds",()=>{
 expect(applyEscrowDebit(amount(5203),amount(6000),amount(5036))).toEqual(amount(167));expect(applyEscrowDebit(amount(5164),amount(6000),amount(-736))).toEqual(amount(5900));expect(()=>applyEscrowDebit(amount(100),amount(6000),amount(101))).toThrow();expect(()=>applyEscrowDebit(amount(5900),amount(6000),amount(-101))).toThrow();
});
test("unfunded stock refuses without consuming the snapshot",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(6000));const evidence=snapshot(1,0,[row()]);expect(()=>journal.receiveFunded("1",amount(law.physical),evidence,amount(5203),amount(6000))).toThrow();expect(journal.receiveFunded("1",amount(law.physical),evidence,amount(6000),amount(6000)).remaining).toEqual(amount(law.remaining));
});
test("worker and issuer independently reconcile the same escrow fixture",()=>{
 const worker=new EscrowDebitJournal(),issuer=new EscrowDebitJournal(),live=row({status:1,redeemed:amount(0)});for(const journal of [worker,issuer])journal.issue("1",amount(1000));
 const first=snapshot(1,0,[live]);expect(receive(worker,"1",amount(0),first)).toEqual(receive(issuer,"1",amount(0),first));for(const journal of [worker,issuer])journal.issue("2",amount(5203));
 const second=snapshot(2,1,[row()]);expect(()=>receive(issuer,"2",amount(law.physical),{...second,source:["2","2","3"]})).toThrow();expect(receive(worker,"2",amount(law.physical),second)).toEqual(receive(issuer,"2",amount(law.physical),second));
});
test("worker source retains the same escrow validation",()=>{
 const worker=new Function(`${escrowDebitJournalSource()};return {Journal:EscrowDebitJournal,apply:applyEscrowDebit}`)();const journal=new worker.Journal();journal.issue("1",amount(6000));const debit=receive(journal,"1",amount(law.physical),snapshot(1,0,[row()])).debit;expect(worker.apply(amount(6000),amount(6000),debit)).toEqual(amount(law.remaining));
});
test("settled epochs retire without reopening replay authority",()=>{
 const journal=new EscrowDebitJournal();for(let i=1;i<=512;i++){journal.issue(String(i),amount(100));receive(journal,String(i),amount(1),snapshot(i,i-1,[]))}
 expect(journal.retainedOriginCount).toBe(0);expect(()=>journal.issue("1",amount(100))).toThrow();
});
test("one turn and one successor bound pending authority",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(100));journal.issue("2",amount(100));expect(()=>journal.issue("3",amount(100))).toThrow();journal.discard("1");journal.issue("3",amount(100));expect(journal.retainedOriginCount).toBe(2);expect(()=>journal.issue("1",amount(100))).toThrow();
});
test("rejects unfunded redemptions",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(100));expect(()=>receive(journal,"1",amount(736),snapshot(1,0,[row()]))).toThrow();
});
test("each escrow currency is independently funded",()=>{
 for(const axis of ["items","work","release","capacity"] as const){const journal=new EscrowDebitJournal(),grant={...amount(1000),[axis]:0};journal.issue("1",grant);const held={...amount(0),[axis]:1};expect(()=>receive(journal,"1",held,snapshot(1,0,[row({held,redeemed:held})]))).toThrow()}
});
test("settled row retirement retains its spent origin",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(1000));const done=row({held:amount(500),redeemed:amount(500)}),live=row({serial:"2",status:1,held:amount(500),redeemed:amount(0)});
 receive(journal,"1",amount(500),snapshot(1,0,[done,live]));journal.issue("2",amount(1000));receive(journal,"2",amount(0),snapshot(2,1,[live]));journal.issue("3",amount(1000));
 expect(()=>receive(journal,"3",amount(1000),snapshot(3,2,[{...live,status:2,held:amount(1000),redeemed:amount(1000)}]))).toThrow();
});
test("acknowledged tombstones cannot be replayed as new claims",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(6000));receive(journal,"1",amount(law.physical),snapshot(1,0,[row()]));journal.issue("2",amount(6000));receive(journal,"2",amount(0),snapshot(2,1,[]));journal.issue("3",amount(6000));expect(()=>receive(journal,"3",amount(law.redeemed),snapshot(3,2,[row({originEpoch:"3"})]))).toThrow();
});
test("successor must fund and can redeem a carried hold",()=>{
 const journal=new EscrowDebitJournal();journal.issue("1",amount(6000));const live=row({status:1,redeemed:amount(0),released:amount(0)});
 receive(journal,"1",amount(100),snapshot(1,0,[live]));journal.issue("2",amount(700));expect(()=>journal.succeedFunded("2",amount(700),amount(700))).toThrow();journal.discard("2");expect(()=>journal.issue("2",amount(700))).toThrow();
 journal.issue("3",amount(1000));expect(()=>journal.succeedFunded("3",amount(500),amount(1000))).toThrow();expect(journal.succeedFunded("3",amount(1000),amount(1000))).toEqual({held:amount(736),remaining:amount(264)});expect(()=>journal.discard("3")).toThrow();expect(journal.receiveFunded("3",amount(736),snapshot(2,1,[row()]),amount(264),amount(1000))).toEqual({fresh:amount(0),held:amount(0),debit:amount(0),remaining:amount(264)});
});
test("SRE1 exact bytes retain row identity and reject malformed extents",()=>{
 const bytes=new Uint8Array(232),view=new DataView(bytes.buffer);bytes.set([83,82,69,49]);view.setUint32(4,1,true);
 const words=[1n,2n,3n,1n,0n,1n,2n,3n,4n,0n,1n,1n,2n,0n,736n,0n,0n,0n,0n,736n,0n,0n,0n,0n,0n,0n,0n,0n];words.forEach((v,i)=>view.setBigUint64(8+i*8,v,true));
 expect(decodeEscrowSnapshot(bytes)).toEqual(snapshot(1,0,[row()]));expect(()=>decodeEscrowSnapshot(bytes.subarray(0,231))).toThrow();
 view.setBigUint64(48+9*8,9007199254740992n,true);expect(()=>decodeEscrowSnapshot(bytes)).toThrow();
});
test("SRE1 publication revisions preserve the full u64 range",()=>{
 const bytes=new Uint8Array(48),view=new DataView(bytes.buffer);bytes.set([83,82,69,49]);[1n,2n,3n,9007199254740992n,9007199254740991n].forEach((value,i)=>view.setBigUint64(8+i*8,value,true));expect(decodeEscrowSnapshot(bytes).revision).toBe("9007199254740992");
});
test("SRE1 decoder matches the native guest codec fixture",async()=>{
 const fixture=(await Bun.file(new URL("../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️receipt/🧪️tests/shared.json",import.meta.url)).json()).escrow;
 const bytes=new Uint8Array(48+fixture.rows.length*184),view=new DataView(bytes.buffer);bytes.set([83,82,69,49]);view.setUint32(4,fixture.rows.length,true);[fixture.source,fixture.birth,fixture.recipient,fixture.revision,fixture.acknowledged].forEach((v:number,i:number)=>view.setBigUint64(8+i*8,BigInt(v),true));fixture.rows.forEach((row:number[],i:number)=>row.forEach((v,n)=>view.setBigUint64(48+i*184+n*8,BigInt(v),true)));
 const decoded=decodeEscrowSnapshot(bytes);expect(decoded.source).toEqual(["101","1","202"]);expect([decoded.revision,decoded.acknowledged]).toEqual(["7","6"]);expect(decoded.rows.map(row=>[row.destination,row.extent,row.serial,row.originEpoch,row.status,row.held.copy,row.redeemed.copy])).toEqual([["303","0","1","5",1,200,50],["404","16","2","6",2,64,64]]);
});
