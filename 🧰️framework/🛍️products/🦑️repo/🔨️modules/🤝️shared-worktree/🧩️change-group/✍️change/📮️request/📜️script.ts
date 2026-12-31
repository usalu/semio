/** 📜️ One look at a named set that is due, in a process of its own: `{root, group}` in, exit code 0 when it was looked at.
 * @see ./🟦️.ts `retryChangeV1` */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {agentMeshPortsV1,sendAgentMessageV1} from "../../../../📮️agent-mesh/🛰️service/🟦️.ts";
import {guardPortsV1} from "../../🔌️adapters/🟦️.ts";
import {runChangeCommandV1} from "../🟦️.ts";
import {retryChangeV1} from "./🟦️.ts";

if(import.meta.main){
 const{root,group}=JSON.parse(await Bun.stdin.text()) as {root:string;group:string},{originId,storeRoot}=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {originId:string;storeRoot:string};
 const{tools,journal}=guardPortsV1(root);
 try{
  await retryChangeV1(root,group,{
   publish:(author,language)=>runChangeCommandV1({root,cwd:root,words:["publish"],language,environment:{SEMIO_AGENT_ID:author},tools,journal}),
   tell:async(author,text)=>{try{await sendAgentMessageV1(agentMeshPortsV1(root,storeRoot,originId),{to:{origin:originId,session:author==="person"?null:author},text:`${text.en}\n${text.de}`,session:null});return true;}catch(error){console.error(String(error));return false;}}
  });
 }finally{tools.stop();}
}

