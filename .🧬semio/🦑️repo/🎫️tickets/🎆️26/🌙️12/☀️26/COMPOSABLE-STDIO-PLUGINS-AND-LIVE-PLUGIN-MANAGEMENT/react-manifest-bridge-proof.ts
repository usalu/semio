import {expect,mock} from "bun:test";
const cases: {name:string,run:()=>unknown}[]=[];
mock.module("vitest",()=>({expect,it:(name:string,run:()=>unknown)=>cases.push({name,run})}));
await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.test.ts");
if(!cases.length)throw Error("no tests");for(const item of cases){await item.run();console.log("PASS "+item.name)}
