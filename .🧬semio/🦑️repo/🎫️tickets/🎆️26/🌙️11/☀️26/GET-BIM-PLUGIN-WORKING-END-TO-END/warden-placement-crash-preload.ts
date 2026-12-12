import {plugin} from "bun";
import {dirname,join} from "node:path";

plugin({
 name:"ticket-machine-state-placement-failure",
 setup(build){
  build.onLoad({filter:/machine-state.*\.ts$/u},async ({path})=>{
   if(!path.endsWith("/🏠️machine-state/🟦️.ts"))return;
   const schema=await Bun.file(join(dirname(path),"🧬️schema","🔣️.json")).json();
   delete schema.definitions.Placement;
   const source=await Bun.file(path).text();
   const binding='import schema from "./🧬️schema/🔣️.json" with {type:"json"};';
   if(!source.includes(binding))throw new Error("Machine-state schema binding changed");
   return {loader:"ts",contents:source.replace(binding,()=>"const schema="+JSON.stringify(schema)+";")};
  });
 }
});
