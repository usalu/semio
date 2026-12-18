import {expect,test} from "bun:test";
import equal from "fast-deep-equal";
import type {ResolvedPluginViewState} from "@semio-tech/framework-manifest";
import cases from "./🔣️cases.json";
import {browserActorInstanceSurfacesV1,projectBrowserActorWindowRosterV1,retainBrowserActorWindowRosterV1} from "./🟦️.ts";
import {ReservationSession} from "../../🧷️actor-reservation/🗃️state/🟦️.ts";

test("host roster binds verified kinds and rejects stale turn snapshots",()=>{
 const kinds=new Set(cases.kinds),view={locale:"en",terminology:"native",windowInstances:cases.windows} as ResolvedPluginViewState;
 const windows=projectBrowserActorWindowRosterV1(view,kinds);
 expect(equal(windows,cases.windows)).toBe(true);
 expect(equal(browserActorInstanceSurfacesV1([{key:"main",bodyKey:"body-main"},{key:"inspector",bodyKey:"body-inspector"}],windows),cases.surfaces)).toBe(true);
 expect(Object.isFrozen(windows)&&windows.every(Object.isFrozen)).toBe(true);
 const retained=retainBrowserActorWindowRosterV1(12n,view,view,windows);
 expect(retained?.generation).toBe(12n);
 expect(retained?.view).toBe(view);
 const replacement={...view,windowInstances:view.windowInstances?.slice(0,1)};
 expect(retainBrowserActorWindowRosterV1(12n,view,replacement,windows)).toBeNull();
 expect(retainBrowserActorWindowRosterV1(12n,view,null,windows)).toBeNull();
 expect(projectBrowserActorWindowRosterV1(replacement,kinds)).toHaveLength(1);
 expect(projectBrowserActorWindowRosterV1({...view,windowInstances:cases.foreign},kinds)).toHaveLength(0);
 for(const invalid of cases.invalid)expect(()=>projectBrowserActorWindowRosterV1({...view,windowInstances:invalid},kinds)).toThrow();
});

test("reservation drops roster access immediately on view replacement, removal or retirement",()=>{
 const view={locale:"en",terminology:"native",windowInstances:cases.windows} as ResolvedPluginViewState;
 const artifact={browserActorViewState:view};
 let live=true;
 const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"main"}}),renderSurfaces:()=>({windows:cases.kinds.map(key=>({key,bodyKey:key})),panels:[]}),assertBrowserActorCurrent:()=>{if(!live)throw Error("retired lease");}};
 const session=new ReservationSession(artifact as never,lease as never,{} as never,()=>{},()=>12n);
 const windows=projectBrowserActorWindowRosterV1(view,session.windowKeys);
 session.renderedWindowRoster=retainBrowserActorWindowRosterV1(session.generation,view,view,windows);
 session.paintingWindowRoster=session.renderedWindowRoster;
 session.recordAcknowledgedWindow(cases.ack.surface,cases.ack.revision);
 session.paintedWindowRevisions.set(cases.ack.surface,session.paintingWindowRevisions.get(cases.ack.surface)!);
 expect(session.paintedWindowRevision(cases.ack.surface)).toBe(cases.ack.revision);
 expect(session.currentWindowRoster()?.windows).toHaveLength(3);
 artifact.browserActorViewState={...view,windowInstances:view.windowInstances?.slice(0,1)};
 expect(session.currentWindowRoster()).toBeNull();
 expect(session.paintedWindowRevision(cases.ack.surface)).toBeNull();
 session.paintingWindowRevisions.clear();session.recordAcknowledgedWindow(cases.ack.surface,cases.ack.revision+1);
 expect(session.paintingWindowRevisions.size).toBe(0);
 session.renderedWindowRoster=retainBrowserActorWindowRosterV1(session.generation,view,artifact.browserActorViewState,windows);
 expect(session.currentWindowRoster()).toBeNull();
 artifact.browserActorViewState=view;
 session.renderedWindowRoster=retainBrowserActorWindowRosterV1(session.generation,view,view,windows);
 live=false;expect(session.currentWindowRoster()).toBeNull();live=true;
 session.abort.abort();
 expect(session.currentWindowRoster()).toBeNull();
});

test("an in-flight projection cannot publish after its source roster changes",async()=>{
 const original={locale:"en",terminology:"native",windowInstances:cases.windows} as ResolvedPluginViewState;
 let current:ResolvedPluginViewState|null=original,finish!:()=>void;
 const waiting=new Promise<void>(resolve=>{finish=resolve;});
 const turn=(async()=>{const windows=projectBrowserActorWindowRosterV1(original,new Set(cases.kinds));await waiting;return retainBrowserActorWindowRosterV1(12n,original,current,windows);})();
 current={...original,windowInstances:original.windowInstances?.slice(0,1)};
 finish();
 expect(await turn).toBeNull();
});
