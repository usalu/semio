import assert from 'node:assert/strict';
import {readdir,readFile} from 'node:fs/promises';
import {join} from 'node:path';
import type {BrowserContext,Page} from 'playwright';

/** 🔎️ Finds the actual bundled store worker, refusing ambiguous or missing candidates. */
export function identifyStoreWorkerV1(files:readonly {path:string;source:string}[]):string {
 const matches=files.filter(file=>file.source.includes('semio-doc-')&&file.source.includes('semio-browser-documents'));
 assert.equal(matches.length,1,'One identifiable packed store worker required'); return matches[0]!.path;
}
function bootstrap(channel:string,role:string):void {
 const Native=globalThis.BroadcastChannel, control=new Native(channel); let hold=false; const held:Array<()=>void>=[];
 const tell=(event:string,extra:object={})=>control.postMessage({from:'worker',role,event,...extra});
 const locks=globalThis.navigator?.locks;if(locks){const proto=Object.getPrototypeOf(locks),request=proto.request;proto.request=function(name:string,options:any,callback?:any){const fn=typeof options==='function'?options:callback;const observed=(lock:any)=>{if(typeof name==='string'&&name.startsWith('semio-browser-documents:'))tell('lock',{name,granted:lock!==null});return fn(lock);};return typeof options==='function'?request.call(this,name,observed):request.call(this,name,options,observed);};}
 control.onmessage=e=>{const m=e.data;if(m?.to!==role)return;if(m.command==='hold'){hold=true;tell('hold-ready',{token:m.token});}if(m.command==='release'){hold=false;for(const f of held.splice(0))f();tell('released',{token:m.token});}};
 globalThis.BroadcastChannel=class extends Native {
  testName:string; testHandler:((event:MessageEvent)=>void)|null=null;
  constructor(name:string){super(name);this.testName=name;if(name.startsWith('semio-doc-'))super.addEventListener('message',event=>{const deliver=()=>this.testHandler?.call(this,event);if(hold&&event.data?.kind==='documentBackbone'){held.push(()=>{tell('delivered',{channel:name,bytes:Array.from(event.data.message)});deliver();});tell('held',{channel:name,bytes:Array.from(event.data.message)});}else deliver();});}
  set onmessage(handler:((event:MessageEvent)=>void)|null){if(this.testName?.startsWith('semio-doc-'))this.testHandler=handler;else super.onmessage=handler;}
  get onmessage(){return this.testName?.startsWith('semio-doc-')?this.testHandler:super.onmessage;}
  postMessage(value:any){if(this.testName?.startsWith('semio-doc-')&&value?.kind==='documentBackbone'&&value.message instanceof Uint8Array)tell('sent',{channel:this.testName,bytes:Array.from(value.message)});return super.postMessage(value);}
 }; tell('instrumented');
}
/** 🪝️ Instruments only peer delivery, with control and exact emitted frame telemetry. */
export function workerInjectionV1(channel:string,role:string):string {return '('+bootstrap.toString()+')('+JSON.stringify(channel)+','+JSON.stringify(role)+');';}

/** 🧰️ Serves original packed worker bytes with an opt-in relay probe; all other traffic stays unchanged. */
export async function installPeerProbeV1(context:BrowserContext,folder:string,channel:string):Promise<string>{
 const assets=join(folder,'assets'),names=await readdir(assets),files=await Promise.all(names.filter(n=>n.endsWith('.js')).map(async n=>({path:'/assets/'+n,source:await readFile(join(assets,n),'utf8')})));
 const workerPath=identifyStoreWorkerV1(files);
 await context.route('**/*',async route=>{
  const url=new URL(route.request().url()),role=url.searchParams.get('__semio_recovery_role');
  if(url.pathname!==workerPath||!role){await route.continue();return;}
  assert.ok(role==='writer'||role==='follower');
  const response=await route.fetch(),body=await response.text();
  assert.ok(body.includes('semio-doc-')&&body.includes('semio-browser-documents'),'Unexpected worker bytes');
  const headers={...response.headers()};delete headers['content-length'];delete headers['content-encoding'];
  await route.fulfill({response,headers,body:workerInjectionV1(channel,role)+'\n'+body});
 });
 return workerPath;
}
/** 🪟️ Tags the target worker before startup and collects its test-only relay events. */
export async function tagPeerPageV1(page:Page,workerPath:string,channel:string,role:'writer'|'follower'):Promise<void>{
 await page.addInitScript(({workerPath,channel,role})=>{
  const bus=new BroadcastChannel(channel),events:any[]=[];bus.onmessage=e=>{if(e.data?.from==='worker')events.push(e.data)};
  const wire:any[]=[];
  const capture=(direction:string,value:any)=>{if(value?.wire instanceof Uint8Array)wire.push(value.wire.length<=1048576?{direction,bytes:Array.from(value.wire)}:{direction,oversize:value.wire.length});};
  (window as any).__peerProbe={events,wire,send:(command:string,token:string)=>bus.postMessage({to:role,command,token})};
  const Original=Worker;globalThis.Worker=new Proxy(Original,{construct(target,args,newTarget){const url=new URL(String(args[0]),location.href);if(url.pathname===workerPath){url.searchParams.set('__semio_recovery_role',role);args[0]=url.href;}const worker=Reflect.construct(target,args,newTarget);if(url.pathname===workerPath){const send=worker.postMessage.bind(worker);worker.postMessage=(value:any,options?:any)=>{capture('in',value);return send(value,options);};worker.addEventListener('message',(event:MessageEvent)=>{capture('out',event.data);});}return worker;}});
 },{workerPath,channel,role});
}
