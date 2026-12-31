/** ✉️ Sends the letters of a JSON file `[{to,key,en,de}]` to all agent sessions of a machine, once per key, through the agent mesh; without `--send` it prints them. Usage, from the checkout root: repo ./<this file> <letters.json> [--send] */
import {readFileSync} from "node:fs";
import {agentMeshPortsV1,sendKeyedAgentMessageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📮️agent-mesh/🛰️service/🟦️.ts";
const [file,mode]=process.argv.slice(2),root=process.cwd(),{originId,storeRoot}=JSON.parse(readFileSync(`${root}/.cache/f/machine.json`,"utf8")) as {originId:string;storeRoot:string};
for(const letter of JSON.parse(readFileSync(file!,"utf8")) as {to:string;key:string;en:string;de:string}[]){
 if(mode!=="--send"){console.log(`## ${letter.to}\n${letter.en}\n\n${letter.de}\n`);continue;}
 console.log(letter.to,JSON.stringify(await sendKeyedAgentMessageV1(agentMeshPortsV1(root,storeRoot,originId),{...letter,session:null})));
}
