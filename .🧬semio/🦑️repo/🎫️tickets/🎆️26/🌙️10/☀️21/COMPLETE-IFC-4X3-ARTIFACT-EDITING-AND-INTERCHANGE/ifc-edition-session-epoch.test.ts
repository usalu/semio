import { expect, test } from "bun:test";
import { path, preimage, postimage, register } from "./ifc-edition-session-epoch-shadow.ts";
register();
const { EditionSession } = await import(path);
class FakeWorker {
 static all: FakeWorker[] = [];
 onmessage: ((event: {data: any}) => void) | null = null;
 onerror: ((event: any) => void) | null = null;
 onmessageerror: (() => void) | null = null;
 terminated = false;
 sent: any[] = [];
 constructor() { FakeWorker.all.push(this); }
 postMessage(value: any): void { this.sent.push(value); }
 terminate(): void { this.terminated = true; }
 reply(data: any): void { this.onmessage?.({data}); }
}
const old = globalThis.Worker;
Object.defineProperty(globalThis, "Worker", {value:FakeWorker, configurable:true, writable:true});
const opened = (revision="0") => ({kind:"opened",preview:{entities:[],meshes:[],findings:[],limited:false},state:{revision,canUndo:false,canRedo:false}});
const tick = () => Promise.resolve();
const fresh = () => new EditionSession("IFC4", new Blob(["fixture"]));
const connect = async (session: InstanceType<typeof EditionSession>) => { const p=session.open({}); const w=FakeWorker.all.at(-1)!; w.reply(opened()); await p; return w; };

test("old abort cannot terminate a replacement; stale messages and progress are ignored", async () => {
 const s=fresh(), a=new AbortController(); let progress=0;
 const first=s.open({signal:a.signal,progress:()=>progress++}).catch((e:unknown)=>e);
 const wa=FakeWorker.all.at(-1)!, late=wa.onmessage!;
 a.abort(new Error("cancel A"));
 const second=s.open({}); const wb=FakeWorker.all.at(-1)!;
 await first; expect(wb.terminated).toBe(false);
 late({data:{kind:"progress",phase:"old",completed:1,total:1}}); late({data:opened("stale")});
 expect(progress).toBe(0); wb.reply(opened("new")); await second; s.close();
});
test("explicit close settles pending exactly once", async () => {
 const s=fresh(); const first=s.open({}).then(()=>"resolved",()=>"rejected"); const w=FakeWorker.all.at(-1)!;
 s.close(); expect(await first).toBe("rejected"); expect(w.terminated).toBe(true); s.close();
});
test("overlapping requests cannot replace each others handler", async () => {
 const s=fresh(), w=await connect(s);
 const a=s.readSpatial({}); await tick();
 const b=s.readSpatial({}).then(()=>"resolved",()=>"busy"); await tick();
 expect(await b).toBe("busy"); expect(w.terminated).toBe(false);
 w.reply({kind:"spatial",index:{rows:[]}}); expect(await a).toEqual({rows:[]}); s.close();
});
test("revision follows acknowledged edits and canceled uncertain edit is not replayed", async () => {
 const s=fresh(), w=await connect(s);
 const a=s.edit({kind:"set",id:1n,value:"one"},{}); await tick();
 expect(w.sent.at(-1).revision).toBe("0");
 w.reply({kind:"edited",change:{id:1n,value:"one"},state:{revision:"1",canUndo:true,canRedo:false}}); await a;
 const abort=new AbortController(); const b=s.edit({kind:"set",id:1n,value:"two"},{signal:abort.signal}).catch((e:unknown)=>e); await tick();
 expect(w.sent.at(-1).revision).toBe("1"); abort.abort(new Error("uncertain")); await b;
 const resume=s.readSpatial({}); const next=FakeWorker.all.at(-1)!; expect(next.sent[0].replay).toEqual([{kind:"set",id:1n,value:"one"}]);
 next.reply(opened("1")); for(let i=0;i<8;i++) await tick(); expect(next.sent.at(-1).revision).toBe("1");
 next.reply({kind:"spatial",index:{rows:[]}}); await resume; s.close();
});
test("exact owner preimage and transform are pinned",()=>{expect(preimage).toHaveLength(64);expect(postimage).toHaveLength(64);});
