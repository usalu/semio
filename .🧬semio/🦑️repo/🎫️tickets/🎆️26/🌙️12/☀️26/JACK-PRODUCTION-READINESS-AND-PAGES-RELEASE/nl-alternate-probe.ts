import {mkdtempSync,rmSync,symlinkSync} from "node:fs";
import {join} from "node:path";
import {toolBuilderPortsV1,toolLastGoodV1} from "./🗑️generated/nl/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🧰️tool-check/🔌️builder/🟦️.ts";

const root=process.cwd(),alternate=mkdtempSync(join(import.meta.dirname,"🗑️generated/nl-alt-"));
try{
 symlinkSync(join(root,"🧰️framework"),join(alternate,"🧰️framework"),"junction");
 const ports=await toolBuilderPortsV1(alternate,{read:()=>undefined},toolLastGoodV1([]),"en");
 if(ports.stars("example.ts",'export * from "./fixture";').length!==1)throw Error("alternate-root parser failed");
 console.log("alternate linked root passed");
}finally{rmSync(alternate,{recursive:true,force:true});}
