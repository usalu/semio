import assert from "node:assert/strict";
const {markRetirementV1}=await import(process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧺️handle-ui-intake/🔍️retirement-trace/🟦️.ts");
const name="semio.instance.lifecycle.retired";
let enabled=false;Object.defineProperty(globalThis,"localStorage",{configurable:true,value:{getItem:()=>enabled?"1":null}});
performance.clearMarks(name);markRetirementV1(name,"fixture",7);assert.equal(performance.getEntriesByName(name).length,0);
enabled=true;for(let i=0;i<130;i++)markRetirementV1(name,"fixture",7);const marks=performance.getEntriesByName(name) as PerformanceMark[];assert.equal(marks.length,2);assert.deepEqual(marks[0]!.detail,{pluginId:"fixture",instanceId:7});performance.clearMarks(name);console.log("retirement marks gated and bounded");
