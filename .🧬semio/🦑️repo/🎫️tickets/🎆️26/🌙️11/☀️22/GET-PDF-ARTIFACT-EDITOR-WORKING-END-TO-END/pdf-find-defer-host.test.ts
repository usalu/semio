import {expect, test} from 'bun:test';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const base='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/';
const load=(name:string)=>import(pathToFileURL(resolve(process.cwd(),base+name)).href);
const {makeEffectDispatchOne}=await load('🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts');
const {scheduleDispatchAction}=await load('🛠️ShellHelpers/🎞️media-import/🟦️.ts');
const app={id:'editor',defaultModeId:'read',modes:[{id:'read'}],actions:[],windowKinds:[{id:'pdf.view',actions:[{id:'set-query'}]}]};
const original={activeModeId:'read',windowId:'pdf.view',activeWindowKindId:'pdf.view',windowInstances:[{id:'pdf.view',windowKindId:'pdf.view'}]};
const session={pluginId:'pdf',instanceId:7,app,viewState:original};
const args={windowId:'pdf.view',windowKindId:'pdf.view',text:'A',extra:'continue'};
function harness(){
 let current=true,callback:(()=>void)|undefined,view:any=original;const calls:any[]=[],responses:any[]=[];
 const scheduler={schedule(fn:()=>void){callback=fn;return ()=>{callback=undefined}}};
 const entry={handle:{handleAction:async(instance:number,body:string,state:unknown)=>{calls.push({instance,invocation:JSON.parse(body),state});return {output:{}}}}};
 const dispatch=makeEffectDispatchOne(entry as any,session as any,async(response:any)=>{responses.push(response)},()=>current,()=>view);
 const arm=()=>scheduleDispatchAction('set-query',args,0,dispatch,scheduler as any);
 return {calls,responses,arm,fire:async()=>{if(!callback)throw Error('not scheduled');callback();await Promise.resolve();await Promise.resolve();},retire:()=>{current=false},setView:(next:any)=>{view=next}};
}
test('real delayed dispatcher preserves args and rejects a retired owner',async()=>{
 const h=harness();h.arm();h.retire();await h.fire();expect(h.calls).toHaveLength(0);
 const live=harness();live.arm();await live.fire();expect(live.calls).toHaveLength(1);expect(live.calls[0].invocation.arguments).toMatchObject(args);expect(live.calls[0].instance).toBe(7);
});
test('real delayed dispatcher accepts a changed active window without projecting the target',async()=>{
 const h=harness();h.arm();h.setView({...original,windowId:'pdf.other',activeWindowKindId:'pdf.other',windowInstances:[...original.windowInstances,{id:'pdf.other',windowKindId:'pdf.other'}]});await h.fire();
 expect(h.calls).toHaveLength(1);expect(h.calls[0].invocation.address.windowInstanceId).toBe('pdf.view');expect(h.calls[0].state.windowId).toBe('pdf.other');
});
test('real dispatcher forwards an unqualified continuation without a query epoch or window-lifetime token',async()=>{
 const h=harness();h.arm();h.setView({...original,windowInstances:[{id:'pdf.view',windowKindId:'pdf.view'}]});await h.fire();
 expect(h.calls).toHaveLength(1);expect(h.calls[0].invocation.arguments).toEqual(args);
});
