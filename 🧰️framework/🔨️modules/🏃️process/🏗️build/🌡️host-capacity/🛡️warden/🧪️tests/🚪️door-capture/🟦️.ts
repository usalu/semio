import{REPO_LIGHT_WARDEN_DOORS_V1,REPO_QUIET_WARDEN_DOORS_V1}from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🛡️warden/🟦️.ts";
import{expect,test}from"bun:test";
import{unadmittedWardenRootsV1,planWardenSignalsV1,HOST_WARDEN_TABLES_V1,type HostWardenRowV1,type HostWardenSubjectV1}from"../../🟦️.ts";
import fixture from "./🔣️.json";

/** 🚪️ The front door of a light command captures its snapshot before it asks for a grant: the warden must not end it as an unadmitted tree (exit 130).
 * @see ../../🧬️schema/🔣️.json (`Doors`) */
test("only a process that is not the front door of repo is an unadmitted root",()=>{
 for(const entry of fixture.cases){
  const rows:HostWardenRowV1[]=[{pid:1,parent:0,group:1,memoryKilobytes:1000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command:"/sbin/launchd"},{pid:11,parent:1,group:11,memoryKilobytes:380000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command:entry.command}];
  const subject={id:"p11",pid:11,kind:"bun-eval",rank:53,elapsedSeconds:600,megabytes:370,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,parent:1,admission:512} as HostWardenSubjectV1;
  expect(unadmittedWardenRootsV1(rows,[subject],[],[],REPO_LIGHT_WARDEN_DOORS_V1).length>0,entry.name).toBe(entry.unadmitted);
  expect(unadmittedWardenRootsV1(rows,[subject],[],[],[]).length).toBe(1);
 }
});

/** 🤫️ A tool below the native process of a light query (`repo tools exec --light`) is no unadmitted root, a tree signal never reaches the query, and a plain `repo tools exec` is no light query.
 * @see ../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🔣️.json (`quiet`) */
test("a tool run by a light query is never an unadmitted root and never signalled",()=>{
 const row=(pid:number,parent:number,command:string):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:300000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command});
 const child=(pid:number)=>({id:"p"+pid,pid,kind:"bun-eval",rank:53,elapsedSeconds:600,megabytes:300,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,parent:10,admission:512}) as HostWardenSubjectV1;
 const bunEval="/x/bun -e await Bun.sleep(1)";
 const light=[row(1,0,"/sbin/launchd"),row(10,1,"/g/h/repo tools exec --light bun -- -e 1"),row(11,10,bunEval)],plain=[row(1,0,"/sbin/launchd"),row(10,1,"/g/h/repo tools exec bun -- -e 1"),row(11,10,bunEval)];
 expect(unadmittedWardenRootsV1(light,[child(11)],[],[],REPO_LIGHT_WARDEN_DOORS_V1).length).toBe(0);
 expect(unadmittedWardenRootsV1(plain,[child(11)],[],[],REPO_LIGHT_WARDEN_DOORS_V1).length).toBe(1);
 const tables={...HOST_WARDEN_TABLES_V1,never:[...HOST_WARDEN_TABLES_V1.never,...REPO_QUIET_WARDEN_DOORS_V1]};
 const tree=[row(1,0,"/sbin/launchd"),row(20,1,"cargo test -p x"),row(21,20,"/x/test-binary"),row(22,21,"/g/h/repo tools exec --light rustup -- which cargo"),row(23,22,"/u/.cargo/bin/rustup which cargo")];
 expect(planWardenSignalsV1(tree,{pid:20,scope:"tree"},tables)).toEqual([20,21]);
 expect(planWardenSignalsV1(tree,{pid:20,scope:"tree"})).toEqual([20,21,22,23]);
});
