import {expect, test} from "bun:test";
import Ajv from "ajv";
import schema from "./terminal-receipt-laws.schema.json" with {type:"json"};
import laws from "./terminal-receipt-laws.json" with {type:"json"};

type Identity=Readonly<{actor:string;loan:string;step:string;request:string}>;
const same=(a:Identity,b:Identity)=>a.actor===b.actor&&a.loan===b.loan&&a.step===b.step&&a.request===b.request;
class WorkerFixture {
 private retained:{identity:Identity;bytes:Uint8Array}|null=null;
 retain(identity:Identity,bytes:Uint8Array,paid:boolean){if(!paid||this.retained||bytes.length>4096)return false;this.retained={identity:{...identity},bytes:bytes.slice()};return true;}
 reply(identity:Identity){const held=this.retained;return held&&same(held.identity,identity)?held.bytes.slice():null;}
 settle(identity:Identity,bytes:Uint8Array){const held=this.retained;if(!held||!same(held.identity,identity)||held.bytes.length!==bytes.length||!held.bytes.every((v,i)=>v===bytes[i]))return false;this.retained=null;return true;}
 get held(){return this.retained!==null;}
}
class WindowFixture {
 state:"empty"|"received"|"applied"|"ambiguous"="empty";applications=0;private bytes:Uint8Array|null=null;
 constructor(private readonly identity:Identity){}
 receive(identity:Identity,bytes:Uint8Array|null){if(!bytes||!same(this.identity,identity))return false;if(this.bytes&&(this.bytes.length!==bytes.length||!this.bytes.every((v,i)=>v===bytes[i])))return false;if(this.state==="ambiguous")return false;if(this.state==="empty"){this.bytes=bytes.slice();this.state="received";}return true;}
 apply(ok:boolean){if(this.state!=="received")return false;this.applications++;this.state=ok?"applied":"ambiguous";return ok;}
 receipt(){return this.state==="applied"?this.bytes?.slice()??null:null;}
}
const key={actor:"actor-1",loan:"loan-1",step:"cancel",request:"request-1"},foreign={...key,request:"request-2"},payload=new Uint8Array([5,8,13]);
test("receipt laws are closed under independent schema validation",()=>{const check=new Ajv({strict:false}).compile(schema);expect(check(laws)).toBe(true);expect(check([{...laws[0],steps:["forge"]}])).toBe(false);});
test("paid, lost, duplicate, foreign and partial cases obey one-shot receipt custody",()=>{for(const law of laws){const worker=new WorkerFixture(),window=new WindowFixture(key);for(const step of law.steps){switch(step){case "retain":expect(worker.retain(key,payload,true)).toBe(true);break;case "unpaid":expect(worker.retain(key,payload,false)).toBe(false);break;case "lost":expect(worker.reply(key)).toEqual(payload);break;case "foreign":expect(window.receive(foreign,worker.reply(foreign))).toBe(false);break;case "receive":window.receive(key,worker.reply(key));break;case "apply-ok":expect(window.apply(true)).toBe(true);break;case "apply-partial":expect(window.apply(false)).toBe(false);break;case "duplicate":window.receive(key,worker.reply(key));expect(window.apply(true)).toBe(false);break;case "settle":{const receipt=window.receipt();if(receipt)worker.settle(key,receipt);break;}}}expect(worker.held).toBe(law.workerHeld);expect(window.state).toBe(law.windowState);expect(window.applications).toBe(law.applications);}});
test("capacity and exact settlement refuse stale or mutated data",()=>{const worker=new WorkerFixture();expect(worker.retain(key,new Uint8Array(4097),true)).toBe(false);expect(worker.retain(key,payload,true)).toBe(true);expect(worker.settle({...key,loan:"foreign"},payload)).toBe(false);expect(worker.settle(key,new Uint8Array([5,8,14]))).toBe(false);expect(worker.held).toBe(true);});
