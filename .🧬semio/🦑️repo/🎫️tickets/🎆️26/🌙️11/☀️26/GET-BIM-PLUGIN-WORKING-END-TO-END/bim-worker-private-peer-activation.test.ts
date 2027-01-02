import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),tr=new Bun.Transpiler({loader:"ts"}),d=join(g,"bim-worker-private-peer-activation-stage"),r=JSON.parse(readFileSync(join(d,"review.json"),"utf8")),s=readFileSync(join(d,r.changes[0].after),"utf8");
const a=s.indexOf("export function createUninstalledArtifactV1("),b=s.indexOf("\nexport function openArtifact(",a),c=s.indexOf("export function listenToPeers(");
if([a,b,c].some(n=>n<0))throw Error("source boundary");const code=tr.transformSync(s.slice(a,b).replace("export function","function")+"\n"+s.slice(c).replace("export function","function"));
function fixture(fail=false){
 const channels:any[]=[],published:any[]=[],old={runtimeKey:"key",openClientInstanceId:"old",closed:false},owners=new Map([["key",old]]);class Channel{closed=false;handler:any=null;constructor(public name:string){channels.push(this)}set onmessage(v:any){if(fail)throw Error("listener failed");this.handler=v}get onmessage(){return this.handler}close(){this.closed=true}}
 const make=new Function("BroadcastChannel","documentRuntimeKeyForConfig","documentSharingKeyV1","newArtifactState","localAtomicDocumentFrames","parseDocumentBackboneTransportMessage","hubBinding","emitEvent","foldRemoteConfigFacet",code+";return createUninstalledArtifactV1")(Channel,()=>"key",()=>"share",(_:any,key:string,channel:any,client:string)=>({runtimeKey:key,channel,openClientInstanceId:client,closed:false,docAbort:new AbortController(),config:{documentId:"d"}}),()=>Promise.resolve(null),()=>({envelopes:[]}),()=>null,(_:any,e:any)=>published.push(e),()=>published.push("fold"));
 return {channels,published,old,owners,make};
}
test("private real peer listener cannot publish before activation and is discarded exactly",async()=>{const f=fixture(),candidate=f.make({clientInstanceId:"new"});expect(typeof f.channels[0].handler).toBe("function");await f.channels[0].handler({data:[{}]});expect(f.published).toEqual([]);expect(f.owners.get("key")).toBe(f.old);expect(candidate.discard()).toBe(true);expect(f.channels[0].closed).toBe(true);expect(candidate.discard()).toBe(false)});
test("listener attachment failure closes only private candidate and keeps original owner",()=>{const f=fixture(true);expect(()=>f.make({clientInstanceId:"new"})).toThrow("listener failed");expect(f.channels[0].closed).toBe(true);expect(f.owners.get("key")).toBe(f.old);expect(f.old.closed).toBe(false);expect(f.published).toEqual([])});

test("ordinary peer listener still publishes and an asynchronously revoked listener does not",async()=>{
 const events:any[]=[],wait=Promise.withResolvers<any>(),listener=new Function("localAtomicDocumentFrames","parseDocumentBackboneTransportMessage","hubBinding","emitEvent","foldRemoteConfigFacet",tr.transformSync(s.slice(c).replace("export function","function"))+";return listenToPeers")(()=>wait.promise,()=>({kind:"atomic-part"}),()=>null,(_:any,e:any)=>events.push(e),()=>events.push("fold"));
 const normal={channel:{onmessage:null as any},config:{documentId:"d"}};listener(normal);await normal.channel.onmessage({data:[{}]});expect(events).toEqual(["fold",{kind:"remoteMutations",envelopes:[{}]}]);
 let live=true;const guarded={channel:{onmessage:null as any},config:{documentId:"d"}};listener(guarded,()=>live);const task=guarded.channel.onmessage({data:{kind:"documentBackbone",message:new Uint8Array([1])}});live=false;wait.resolve({frames:[new Uint8Array([2])]});await task;expect(events).toEqual(["fold",{kind:"remoteMutations",envelopes:[{}]}]);
});

const vectors=JSON.parse(readFileSync(join(import.meta.dirname,"bim-worker-private-peer-vectors.json"),"utf8"));
for(const row of vectors)test("peer admission vector "+row.name,async()=>{
 const events:any[]=[],wait=Promise.withResolvers<any>(),listener=new Function("localAtomicDocumentFrames","parseDocumentBackboneTransportMessage","hubBinding","emitEvent","foldRemoteConfigFacet",tr.transformSync(s.slice(c).replace("export function","function"))+";return listenToPeers")(()=>wait.promise,()=>({kind:"atomic-part"}),()=>null,(_:any,e:any)=>events.push(e),()=>{});
 let live=row.before;const state={channel:{onmessage:null as any},config:{documentId:"d"}};listener(state,()=>live);const task=state.channel.onmessage({data:{kind:"documentBackbone",message:new Uint8Array([1])}});live=row.after;wait.resolve({frames:[new Uint8Array([2])]});await task;
 const db=new (await import("bun:sqlite")).Database(":memory:");try{const expected=db.query("SELECT ?1 AND ?2 AS emit").get(+row.before,+row.after) as any;expect(Boolean(expected.emit)).toBe(row.emit);expect(events.length>0).toBe(row.emit)}finally{db.close()}
});
