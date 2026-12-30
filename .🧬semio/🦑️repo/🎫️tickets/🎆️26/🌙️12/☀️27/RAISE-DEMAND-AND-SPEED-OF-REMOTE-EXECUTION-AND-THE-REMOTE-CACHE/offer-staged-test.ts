/** 🎭️ Offers test files of a stage to the workers through the very port `repo stage test` uses, without its fallback: nothing is prepared or run on this machine when no worker takes them. Usage, from the checkout root: bun offer-staged-test.ts <stage folder> <file…> */
import {realpathSync} from "node:fs";
const root=realpathSync(process.cwd()),land=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/";
const {landChangesetV1,readLandPolicyV1}=await import(land+"🟦️.ts"),{landRemoteFleetV1}=await import(land+"🛰️remote/🟦️.ts"),[stage,...paths]=process.argv.slice(2),policy=readLandPolicyV1(),stop=new AbortController();
for(const name of ["SIGINT","SIGTERM"] as const)process.once(name,()=>stop.abort());
const changeset=landChangesetV1(realpathSync(stage!),policy);console.log("entries",changeset.entries.map((row:{path:string;op:string})=>row.op+" "+row.path.slice(-60)));
const answer=await landRemoteFleetV1(root,{...process.env},{},policy)({gate:{kind:"tests",paths},changeset,language:"en",notice:(line:string)=>console.log(new Date().toTimeString().slice(0,8),line),signal:stop.signal});
console.log(JSON.stringify(answer,null,1));process.exit(answer.kind==="verdict"&&answer.passed?0:answer.kind==="unavailable"?2:1);
