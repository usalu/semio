import {readFile} from "node:fs/promises";

Bun.plugin({
 name:"slice-kill-baseline",
 setup(build){
  build.onLoad({filter:/👷️slice-pool[/\\]🟨️\.mjs$/u},async({path})=>{
   const source=await readFile(path,"utf8"),guard="if(grant>0&&peak>grant)return false;";
   if(source.split(guard).length!==2)throw new Error("Expected one recovered-host grant guard");
   return{contents:source.replace(guard,""),loader:"js"};
  });
 }
});
