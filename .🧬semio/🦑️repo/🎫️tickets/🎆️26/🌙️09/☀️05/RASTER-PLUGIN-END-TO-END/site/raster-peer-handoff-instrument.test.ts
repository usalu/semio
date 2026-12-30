import {runInNewContext} from 'node:vm';
import {test, expect} from 'bun:test';
import {workerInjectionV1, identifyStoreWorkerV1} from './raster-peer-handoff-instrument';

test('requires one exact worker and installs only targeted peer relay interception', () => {
 expect(identifyStoreWorkerV1([{path:'/a.js',source:'semio-doc- semio-browser-documents'}, {path:'/b.js',source:'other'}])).toBe('/a.js');
 expect(()=>identifyStoreWorkerV1([{path:'/a',source:'semio-doc- semio-browser-documents'},{path:'/b',source:'semio-doc- semio-browser-documents'}])).toThrow();
 const code=workerInjectionV1('test-channel','writer');
 expect(code).toContain('semio-doc-'); expect(code).toContain('documentBackbone'); expect(code).toContain('held');
 expect(()=>new Function(code)).not.toThrow();
});

test('packed handoff remains an explicit callable gate', async () => {
 const gate=await import('./raster-peer-handoff-gate');
 expect(typeof gate.verifyRasterPeerHandoffV1).toBe('function'); expect(typeof gate.verifyRasterPeerWriterAckV1).toBe('function');
});

test('probe holds only peer frames and releases them unchanged', () => {
 const channels=new Map<string,Set<any>>();
 class Bus {name:string;nativeHandler:any=null;listeners:any[]=[];set onmessage(value:any){this.nativeHandler=value;}get onmessage(){return this.nativeHandler;}constructor(name:string){this.name=name;const set=channels.get(name)??new Set();set.add(this);channels.set(name,set);}addEventListener(_name:string,fn:any){this.listeners.push(fn);}postMessage(data:any){for(const peer of channels.get(this.name)??[]){if(peer===this)continue;const event={data};peer.nativeHandler?.(event);for(const fn of peer.listeners)fn(event);}}}
 const global:any={BroadcastChannel:Bus,Uint8Array};global.globalThis=global;runInNewContext(workerInjectionV1('test-channel','writer'),global);
 const commands=new Bus('test-channel'),telemetry:any[]=[];commands.onmessage=(event:any)=>telemetry.push(event.data);const sender=new Bus('semio-doc-one'),receiver=new global.BroadcastChannel('semio-doc-one'),seen:any[]=[];receiver.onmessage=(event:any)=>seen.push(event.data);
 commands.postMessage({to:'writer',command:'hold',token:'1'});const frame={kind:'documentBackbone',message:Uint8Array.of(4,5)};sender.postMessage(frame);sender.postMessage({kind:'other'});expect(seen).toEqual([{kind:'other'}]);
 commands.postMessage({to:'writer',command:'release',token:'2'});expect(seen).toEqual([{kind:'other'},frame]);expect(telemetry.find(row=>row.event==='delivered')?.bytes).toEqual([4,5]);
});

test("lock probe observes real grant and refusal without changing callback results",async()=>{
 class Bus {onmessage:any;constructor(_name:string){}postMessage(value:any){events.push(value);}}
 const events:any[]=[];class Locks {request(name:string,options:any,callback?:any){return Promise.resolve((callback??options)(name.endsWith("deny")?null:{name}));}}
 const locks=new Locks(),global:any={BroadcastChannel:Bus,Uint8Array,navigator:{locks}};global.globalThis=global;runInNewContext(workerInjectionV1("test-channel","writer"),global);
 expect(await locks.request("semio-browser-documents:doc",{ifAvailable:true},(lock:any)=>lock.name)).toBe("semio-browser-documents:doc");
 expect(await locks.request("semio-browser-documents:deny",{ifAvailable:true},(lock:any)=>lock)).toBeNull();
 expect(events.filter(e=>e.event==="lock").map(e=>[e.name,e.granted])).toEqual([["semio-browser-documents:doc",true],["semio-browser-documents:deny",false]]);
});
