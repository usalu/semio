import{REPO_LIGHT_WARDEN_DOORS_V1}from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🛡️warden/🟦️.ts";
import{expect,test}from"bun:test";
import{unadmittedWardenRootsV1,type HostWardenRowV1,type HostWardenSubjectV1}from"../../🟦️.ts";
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
