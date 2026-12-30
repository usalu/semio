import { expect,test } from "vitest";
import { resolveDispatchTarget } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { buildActiveExampleAction } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";

test("a delayed Lowpoly example opens in Lowpoly after focus moves to another app",()=>{
 const lowpoly={id:"editor",controllerId:"lowpoly",modes:[]},other={id:"editor",controllerId:"other",modes:[]},home={id:"home",controllerId:"home",modes:[]};
 const target=resolveDispatchTarget({
  hostMode:true,session:{pluginId:"home",instanceId:1,app:home,viewState:{}},activeWindowIdRef:{current:"other-instance::model"},
  spawnedIdsRef:{current:["lowpoly-instance","other-instance"]},contributorInstancesRef:{current:new Map()},
  panel:{spawnedApps:[{id:"lowpoly-instance",pluginId:"lowpoly",appId:"editor",instanceId:2},{id:"other-instance",pluginId:"other",appId:"editor",instanceId:3}]},
  loadedPlugins:[{handle:{pluginId:"lowpoly"},manifest:{apps:[lowpoly]}},{handle:{pluginId:"other"},manifest:{apps:[other]}}],
  action:buildActiveExampleAction("lowpoly","house",{pluginId:"lowpoly",appId:"editor",instanceId:2,spawnedId:"lowpoly-instance"})
 } as never);
 expect(target.targetSession.pluginId).toBe("lowpoly");expect(target.targetSession.instanceId).toBe(2);
});

test("the captured Lowpoly instance wins over a second instance and refuses after it closes",()=>{
 const app={id:"editor",controllerId:"lowpoly",modes:[]},home={id:"home",controllerId:"home",modes:[]};
 const first={id:"first",pluginId:"lowpoly",appId:"editor",instanceId:2},second={id:"second",pluginId:"lowpoly",appId:"editor",instanceId:3};
 const ports={hostMode:true,session:{pluginId:"home",instanceId:1,app:home,viewState:{}},activeWindowIdRef:{current:"second::model"},spawnedIdsRef:{current:["first","second"]},contributorInstancesRef:{current:new Map()},panel:{spawnedApps:[first,second]},loadedPlugins:[{handle:{pluginId:"lowpoly"},manifest:{apps:[app]}}],action:buildActiveExampleAction("lowpoly","house",{pluginId:"lowpoly",appId:"editor",instanceId:2,spawnedId:"first"})};
 const target=resolveDispatchTarget(ports as never);expect(target.targetSession.instanceId).toBe(2);expect(target.targetMissing).toBe(false);
 ports.panel.spawnedApps=[second];
 const retired=resolveDispatchTarget(ports as never);expect(retired.targetMissing).toBe(true);
});
