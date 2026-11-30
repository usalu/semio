/** 🧭️ Measures the whole-tree inventory of the build graph against the closure-only inventory of one closure on this checkout. Usage: bun slice-inventory-bench.ts <closure.json> (a JSON file with `owners:[{name,root}]`, the projects of the closure). */
import{readFileSync}from"node:fs";
import{workspaceBuildFilesV1,buildGraphMembersV1,buildGraphMembershipV1,buildWalkDescendsV1,graphMemberPredicateV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📁️workspace/🟦️.ts";
import{nodeSlicePortsV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧭️slice-inventory/🔌️node/🟦️.ts";
import{readSliceInventoryV1,inventoryWholeV1,type SlicePortsV1,type SliceOwnerV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧭️slice-inventory/🟦️.ts";
import{connectChangeJournalV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📜️journal/🟦️.ts";

const root=process.cwd(),closure=JSON.parse(readFileSync(process.argv[2]!,"utf8")) as {owners:{name:string;root:string}[]};
const owners:SliceOwnerV1[]=closure.owners.map(owner=>({name:owner.name,root:owner.root,manifest:owner.root+"/📋️project.json"}));
const descends=buildWalkDescendsV1(),member=graphMemberPredicateV1();
const ports:SlicePortsV1=nodeSlicePortsV1(root,{descends:(name,path,parent)=>descends(name,path,parent),member});
const time=async<T>(label:string,work:()=>Promise<T>)=>{const started=performance.now(),value=await work();console.log(JSON.stringify({label,seconds:Math.round((performance.now()-started)/100)/10}));return value;};

const names=owners.map(owner=>owner.name);
const files=await time("whole: workspaceBuildFilesV1 (walk)",()=>workspaceBuildFilesV1(root));
const members=buildGraphMembersV1(files);
await time("whole: buildGraphMembershipV1 (lstat of members and directories)",()=>buildGraphMembershipV1(root,files,undefined));
console.log(JSON.stringify({wholeFiles:files.length,wholeMembers:members.length,closureProjects:names.length}));
const first=await time("closure: cold read (walk only the closure roots)",()=>readSliceInventoryV1(ports,{owners,closure:names}));
console.log(JSON.stringify({closureMembers:first.inventory.members.length,listed:first.listed,stats:first.stats,mode:first.mode}));
const again=await time("closure: stamps (no feed)",()=>readSliceInventoryV1(ports,{owners,closure:names,previous:first.inventory}));
console.log(JSON.stringify({walked:again.walked.length,stamped:again.stamped.length,reused:again.reused.length,listed:again.listed,stats:again.stats}));
const feed=connectChangeJournalV1(root);
const fed=await time("closure: cold read with feed cursor",()=>readSliceInventoryV1({...ports,feed:feed as never},{owners,closure:names}));
const quiet=await time("closure: feed reuse",()=>readSliceInventoryV1({...ports,feed:feed as never},{owners,closure:names,previous:fed.inventory}));
console.log(JSON.stringify({cursor:fed.inventory.cursor??null,walked:quiet.walked.length,stamped:quiet.stamped.length,reused:quiet.reused.length,mode:quiet.mode,reason:quiet.reason??null,listed:quiet.listed,stats:quiet.stats}));
const full=await time("closure: equality check against the whole scan",()=>inventoryWholeV1(ports,{owners,closure:names}));
console.log(JSON.stringify({equal:JSON.stringify(full.closure.members)===JSON.stringify(first.inventory.members),digest:full.closure.digest===first.inventory.digest}));
process.exit(0);
