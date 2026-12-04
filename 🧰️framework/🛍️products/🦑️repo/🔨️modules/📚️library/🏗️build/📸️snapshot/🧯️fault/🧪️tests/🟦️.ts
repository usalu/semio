/** 🧯️ Contract: a path that a command on a source snapshot cannot read is told apart by cause: a snapshot folder that is gone, or a path of the live tree outside the closure, stops the command at once with a precise bilingual message that no retry layer takes for a concurrent edit; a path missing from both trees, and a command outside a snapshot run, are left to the ordinary classification.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {membershipChangeV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import {SnapshotFaultErrorV1,snapshotFaultOfV1} from "../🟦️.ts";

const scratch=(run:(directory:string)=>void)=>()=>{const directory=mkdtempSync(join(tmpdir(),"semio-fault-"));try{run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(root:string,file:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),"x");};
const environment=(live:string,lane:string):Record<string,string>=>({SEMIO_SOURCE_SNAPSHOT:"sha256:x",SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:live,SEMIO_WORKSPACE_ROOT:lane});

test("a path of the live tree that the snapshot lacks is an outside-closure fault, a missing snapshot folder a lane-gone fault",scratch(directory=>{
 const live=join(directory,"live"),lane=join(directory,"lane");put(live,".storybook/📖️stories/🧭️coordination/🟦️.ts");put(lane,"🧰️framework/a.ts");
 const path=join(lane,".storybook/📖️stories/🧭️coordination");
 expect(snapshotFaultOfV1(environment(live,lane),path)).toEqual({kind:"outside-closure",path,root:lane});
 rmSync(lane,{recursive:true,force:true});
 expect(snapshotFaultOfV1(environment(live,lane),path)?.kind).toBe("lane-gone");
}));

test("a path missing from both trees, a path outside the lane and a command outside a snapshot run are not faults",scratch(directory=>{
 const live=join(directory,"live"),lane=join(directory,"lane");put(live,"a.ts");put(lane,"a.ts");
 expect(snapshotFaultOfV1(environment(live,lane),join(lane,"nothing.ts"))).toBeUndefined();
 expect(snapshotFaultOfV1(environment(live,lane),join(directory,"elsewhere/b.ts"))).toBeUndefined();
 expect(snapshotFaultOfV1({},join(lane,"nothing.ts"))).toBeUndefined();
}));

test("the fault error names the path and the root in English and German and is never taken for a concurrent edit",()=>{
 const error=new SnapshotFaultErrorV1({kind:"outside-closure",path:"/l/.storybook",root:"/l"},{});
 expect(error.code).toBe("snapshot-fault");expect(error.message).toContain("/l/.storybook");expect(error.message).toContain("not an edit by another process");expect(error.message).toContain("keine Änderung eines anderen Prozesses");
 expect(membershipChangeV1(error)).toBe(false);
 expect(new SnapshotFaultErrorV1({kind:"lane-gone",path:"/l/a",root:"/l"},{SEMIO_LANGUAGE:"de"}).message).not.toContain("removed from under");
});
