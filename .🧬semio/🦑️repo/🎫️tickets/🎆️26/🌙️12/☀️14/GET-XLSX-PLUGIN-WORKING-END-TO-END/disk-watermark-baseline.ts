import {plugin} from "bun";
import {join} from "node:path";
const root=process.cwd();
const path=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts");
const baseline=join("/Users/ueli/.l/3f08/c/0efa8d33e4f0","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts");
plugin({name:"disk-watermark-source-baseline",setup(builder){
 builder.onLoad({filter:/disk-watermark\/🟦️\.ts$/u},async({path:target})=>{
  if(target!==path)return;
  const contents=await Bun.file(baseline).text();
  if(contents.includes("requireNonHard"))throw new Error("baseline must predate the opt-in");
  process.stderr.write("using captured disk watermark baseline\n");
  return{contents,loader:"ts"};
 });
}});