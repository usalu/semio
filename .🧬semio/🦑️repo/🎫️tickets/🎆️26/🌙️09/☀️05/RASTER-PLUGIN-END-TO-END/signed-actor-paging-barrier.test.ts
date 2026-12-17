import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import * as action from "@semio-tech/framework/browser-bundle/action-handoff";
import {createBrowserActorAppCommandRequestV1} from "@semio-tech/framework/browser-bundle/action-handoff/command";
import {createBrowserActorUiIntentRequestV1} from "@semio-tech/framework/browser-bundle/action-handoff/intent";
const path=resolve(process.cwd(),"🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts");
const source=readFileSync(path,"utf8"),at=source.indexOf("export class BrowserActorActionMailboxV1");if(at<0)throw Error("actual mailbox missing");
let candidate=source.slice(at).replace("export class ","class ");
const original=`    if (this.closed || this.inFlight !== entry) return;
    this.retire(entry);
    entry.reject(new Error("browser-actor-action: completion unconfirmed"));
    this.pump();`;
const proposed=`    if (this.closed || this.inFlight !== entry) return;
    if (entry.abortPaged !== undefined) {
      entry.retiring = true;
      const error = new Error("browser-actor-action: completion unconfirmed");
      let timeout: ReturnType<typeof setTimeout> | undefined;
      const bounded = new Promise<never>((_, reject) => {
        timeout = setTimeout(() => reject(error), this.timeoutMs);
      });
      void Promise.race([Promise.resolve().then(() => entry.abortPaged!()), bounded]).then(() => {
        if (timeout !== undefined) clearTimeout(timeout);
        if (this.closed || this.inFlight !== entry) return;
        this.retire(entry);
        entry.reject(error);
        this.pump();
      }, () => {
        if (timeout !== undefined) clearTimeout(timeout);
        this.close("browser-actor-action: page retirement unconfirmed");
      });
      return;
    }
    this.retire(entry);
    entry.reject(new Error("browser-actor-action: completion unconfirmed"));
    this.pump();`;
if(!candidate.includes(original))throw Error("actual timeout source changed");
candidate=candidate.replace(original,proposed).replace("if (this.closed || this.inFlight === null) return false;","if (this.closed || this.inFlight === null || this.inFlight.retiring === true) return false;");
const compiled=new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(candidate);
const Mailbox=new Function("parseBrowserActorActionRequestV1","parseBrowserActorActionResultV1","browserActorActionOwnerMatchesV1","createBrowserActorAppCommandRequestV1","createBrowserActorUiIntentRequestV1",compiled+"\nreturn BrowserActorActionMailboxV1;")(action.parseBrowserActorActionRequestV1,action.parseBrowserActorActionResultV1,action.browserActorActionOwnerMatchesV1,createBrowserActorAppCommandRequestV1,createBrowserActorUiIntentRequestV1);
const base={scope:{spaceId:"space",documentId:"doc"},verifiedSurfaceId:"surface",appChannelVersion:action.BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"1",instanceId:0,surfaceRevision:1};
const invocation=(commandId:string)=>({address:{owner:{app:{pluginId:"raster",appId:"app"}},commandId},arguments:{}});
const done=(r:any)=>({kind:"browser-actor-action-result",scope:r.scope,verifiedSurfaceId:r.verifiedSurfaceId,appChannelVersion:r.appChannelVersion,activationGeneration:r.activationGeneration,instanceId:r.instanceId,surfaceRevision:r.surfaceRevision,actionSequence:r.actionSequence,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]});
const pause=(n:number)=>new Promise<void>(r=>setTimeout(r,n));

test("source-patched actual mailbox awaits page retirement before sending Undo",async()=>{
 const sent:number[]=[];let release!:()=>void;const ack=new Promise<void>(r=>{release=r});let box:any;
 box=new Mailbox((r:any)=>{sent.push(r.actionSequence);if(r.actionSequence===1)box.inFlight.abortPaged=()=>ack;else box.settle(done(r));},100);
 const first=box.dispatchCommand(base,invocation("paste"),{}),failure=first.then(()=>null,(error:Error)=>error),undo=box.dispatchCommand(base,invocation("undo"),{});
 await pause(110);expect(sent).toEqual([1]);expect(box.settle(done(box.inFlight.request))).toBe(false);release();expect((await failure)?.message).toContain("completion unconfirmed");await undo;expect(sent).toEqual([1,2]);
});
test("source-patched mailbox closes if page retirement never acknowledges",async()=>{
 let box:any;const sent:number[]=[];
 box=new Mailbox((r:any)=>{sent.push(r.actionSequence);box.inFlight.abortPaged=()=>new Promise(()=>{});},15);
 const first=box.dispatchCommand(base,invocation("paste"),{}),second=box.dispatchCommand(base,invocation("undo"),{});
 const both=Promise.allSettled([first,second]);await pause(40);const results=await both;
 expect(results.map(x=>x.status)).toEqual(["rejected","rejected"]);expect(sent).toEqual([1]);expect(box.pending()).toBe(0);
});
