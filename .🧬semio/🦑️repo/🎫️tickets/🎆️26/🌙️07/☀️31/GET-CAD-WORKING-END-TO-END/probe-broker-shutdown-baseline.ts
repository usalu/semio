/** 🧪️ Runs the authored listener test with the older close behavior in memory. */
import {plugin} from "bun";
import {readFileSync} from "node:fs";

plugin({
 name:"cad-broker-baseline",
 setup(build){
  build.onLoad({filter:/admission[/\\]🟦️\.ts$/u},({path})=>{
   const source=readFileSync(path,"utf8");
   if(!source.includes("const connections = new Set<Socket>();"))return {contents:source,loader:"ts"};
   const prior=source.replace("for (const socket of connections) socket.destroy(); }),","for (const entry of [...waiting, ...running]) entry.socket.destroy(); }),");
   if(prior===source)throw Error("Could not select the previous broker close behavior");
   return {contents:prior,loader:"ts"};
  });
 },
});
