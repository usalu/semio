import {test,expect} from "bun:test";
import {plugin} from "bun";
import {resolve} from "node:path";
import {plugin as overlay} from "./ifc-earlier-property-mutation-compose.ts";
plugin(overlay);
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),{EditionSession}=await import(resolve(base,"edition.ts"));
class FakeWorker{static all:FakeWorker[]=[];onmessage:any=null;onerror:any=null;onmessageerror:any=null;sent:any[]=[];terminated=false;constructor(){FakeWorker.all.push(this);}postMessage(data:any){this.sent.push(data);}terminate(){this.terminated=true;}reply(data:any){this.onmessage?.({data});}}
Object.defineProperty(globalThis,"Worker",{value:FakeWorker,configurable:true,writable:true});
const tick=async()=>{for(let i=0;i<20;i++)await Promise.resolve();};
const state=(revision:string)=>({revision,canUndo:revision!=="0",canRedo:false}),opened=(revision:string)=>({kind:"opened",preview:{entities:[],meshes:[],findings:[],limited:false},state:state(revision)}),query=(revision:string,requestId:string)=>({kind:"properties",revision,product:30n,requestId,rows:[],truncated:false});
const edit={kind:"setPrivateLabel" as const,product:30n,set:9002n,relation:9003n,property:9001n,value:"Changed"};
test("ordered query and revision-fenced edit records acknowledgement before returning",async()=>{
 const s=new EditionSession("IFC4",new Blob(["fixture"])),open=s.open({});await tick();const w=FakeWorker.all.at(-1)!;w.reply(opened("0"));await open;
 const a=s.readProperties(30n,"A",{});await tick();expect(w.sent.at(-1).kind).toBe("properties");const b=s.editPropertyAtRevision("0",edit,{});await tick();expect(w.sent.at(-1).kind).toBe("properties");w.reply(query("0","A"));expect((await a).revision).toBe("0");await tick();expect(w.sent.at(-1)).toMatchObject({kind:"edit",revision:"0",edit});
 w.reply({kind:"edited",change:{kind:"property",id:9001n,product:30n,set:9002n,relation:9003n,property:9001n,slot:2,value:"Changed"},state:state("1")});const change=await b;expect(change.kind).toBe("property");expect(s.draftCommands()).toEqual([edit]);expect(s.canUndo).toBe(true);
 const count=w.sent.length;await expect(s.editPropertyAtRevision("0",edit,{})).rejects.toThrow("ifc.label.stale");expect(w.sent.length).toBe(count);await expect(s.edit(edit,{})).rejects.toThrow("ifc.label.revision-required");s.close();
});
test("cancel in-flight query retires only its worker and queued query replays acknowledged commands",async()=>{
 const s=new EditionSession("IFC4",new Blob(["fixture"]),[edit]),open=s.open({});await tick();const old=FakeWorker.all.at(-1)!;old.reply(opened("1"));await open;
 const controller=new AbortController(),a=s.readProperties(30n,"A",{signal:controller.signal}).catch(()=>"canceled");await tick();const b=s.readProperties(30n,"B",{});controller.abort();expect(await a).toBe("canceled");await tick();const next=FakeWorker.all.at(-1)!;expect(old.terminated).toBe(true);expect(next).not.toBe(old);expect(next.sent[0].replay).toEqual([edit]);next.reply(opened("1"));await tick();expect(next.sent.at(-1)).toMatchObject({kind:"properties",revision:"1",requestId:"B"});next.reply(query("1","B"));expect((await b).requestId).toBe("B");s.close();
});

test("preflight fences the tuple and accepted edit survives late selection abort",async()=>{
 const s=new EditionSession("IFC4",new Blob(["fixture"])),open=s.open({});await tick();const w=FakeWorker.all.at(-1)!;w.reply(opened("0"));await open;
 const address={product:30n,set:9002n,relation:9003n,property:9001n},pre=s.checkPrivateLabel("0",address,"check-A",{});await tick();expect(w.sent.at(-1)).toMatchObject({kind:"property-eligibility",revision:"0",requestId:"check-A",...address});w.reply({kind:"property-eligibility",revision:"0",requestId:"check-A",...address,value:"Reference A",eligible:true});expect((await pre).eligible).toBe(true);
 const c=new AbortController(),pending=s.editPropertyAtRevision("0",edit,{signal:c.signal});await tick();w.reply({kind:"edited",change:{kind:"property",id:9001n,...address,slot:2,value:"Changed"},state:state("1")});c.abort();await pending;expect(s.draftCommands()).toEqual([edit]);expect(s.canUndo).toBe(true);
 const before=w.sent.length;await expect(s.checkPrivateLabel("0",address,"old",{})).rejects.toThrow("ifc.label.stale");expect(w.sent.length).toBe(before);
 const bad=s.checkPrivateLabel("1",address,"bad",{});await tick();w.reply({kind:"property-eligibility",revision:"1",requestId:"bad",...address,property:9999n,value:"x",eligible:true});await expect(bad).rejects.toThrow("ifc.label.stale");s.close();
});

test("preflight tuple cannot override its request envelope",async()=>{
 const s=new EditionSession("IFC4",new Blob(["fixture"])),open=s.open({});await tick();const w=FakeWorker.all.at(-1)!;w.reply(opened("0"));await open;
 const address={product:30n,set:9002n,relation:9003n,property:9001n,kind:"edit",revision:"forged",requestId:"forged",edit},pending=s.checkPrivateLabel("0",address,"safe",{});await tick();expect(w.sent.at(-1)).toEqual({kind:"property-eligibility",revision:"0",requestId:"safe",product:30n,set:9002n,relation:9003n,property:9001n});w.reply({kind:"property-eligibility",revision:"0",requestId:"safe",product:30n,set:9002n,relation:9003n,property:9001n,value:"Reference A",eligible:true});await pending;s.close();
});

test("session refuses oversized values before post and accepts supplementary scalar prebound",async()=>{
 for(const edition of ["IFC4","IFC2X3"] as const){const s=new EditionSession(edition,new Blob(["fixture"])),open=s.open({});await tick();const w=FakeWorker.all.at(-1)!;w.reply(opened("0"));await open;const sent=w.sent.length,limit=edition==="IFC4"?510:65534;await expect(s.editPropertyAtRevision("0",{...edit,value:"x".repeat(limit+1)},{})).rejects.toThrow("ifc.label.length");expect(w.sent.length).toBe(sent);expect(s.draftCommands()).toEqual([]);if(edition==="IFC4"){const value="😀".repeat(255),pending=s.editPropertyAtRevision("0",{...edit,value},{});await tick();expect(w.sent.at(-1).edit.value).toBe(value);w.reply({kind:"edited",change:{kind:"property",id:9001n,product:30n,set:9002n,relation:9003n,property:9001n,slot:2,value},state:state("1")});await pending;}s.close();}
});
