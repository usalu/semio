/** 🔀️ Does SEMIO_REPO_CHANGES=off keep the stage tool from trusting the change journal? Asks the real journal of this checkout with and without it and lets the tool's own planner decide over an invented record that is current. Reads only (the journal's marker file aside). usage: bun switch.ts <checkout> */
import {join} from "node:path";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
const root=process.argv[2]!,build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {connectChangeJournalV1}=await import(join(build,"🏡️resident/📜️journal/🟦️.ts")),{stagePlanSyncV1}=await import(join(build,"🚉️land/🎭️stage-run/🔁️change-sync/🟦️.ts"));
const scratch=mkdtempSync(join(process.env.TMPDIR??"/tmp","switch-"));
try{for(const value of ["on","off"]){
 const journal=connectChangeJournalV1(root,{...process.env,SEMIO_REPO_CHANGES:value}),open=connectChangeJournalV1(root,{...process.env,SEMIO_REPO_CHANGES:"on"}),at=await open.cursor();
 const file=join(scratch,"record.json");if("exact" in at)console.log(value,"the journal itself refuses now:",JSON.stringify(at));
 else{writeFileSync(file,JSON.stringify({version:1,epoch:at.epoch,seq:at.seq,at:Date.now(),roots:["🧰️framework"],staged:[]}));
  const plan=await stagePlanSyncV1({manifest:file,journal,warm:true,resync:false,names:["node_modules"],walked:[],now:Date.now,render:(reason:string,detail?:string)=>reason+(detail?": "+detail:"")});
  console.log(value,"->",plan.mode,plan.mode==="full"?plan.reason:plan.rows.length+" rows from the journal");}
}}finally{rmSync(scratch,{recursive:true,force:true});}
