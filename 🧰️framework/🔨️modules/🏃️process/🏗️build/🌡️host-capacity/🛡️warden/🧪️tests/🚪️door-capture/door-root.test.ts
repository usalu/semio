/** 🚪️ Contract: a process started with `--semio-role=door` is a door root, which the warden never cancels (it may be paused), whatever its grant.
 * @see ../../🪓️memory-safety/🔣️.json (the run 13 vectors) */
import {expect,test} from "bun:test";
import {markWardenDoorsV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";

const row=(pid:number,command:string):HostWardenRowV1=>({pid,parent:1,group:pid,memoryKilobytes:1024,stopped:false,elapsedSeconds:10,start:"s",command});
const subject=(pid:number):HostWardenSubjectV1=>({id:`p${pid}`,pid,kind:"bun-eval",rank:50,elapsedSeconds:10,megabytes:340,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,grantMegabytes:512});

test("only the door root is marked, never cancellable, still pausable",()=>{
 const [door,other]=markWardenDoorsV1([subject(1),subject(2)],[row(1,"bun x.js --semio-role=door repo run a"),row(2,"bun y.js repo run b")]);
 expect(door).toMatchObject({door:true,canCancel:false,canSuspend:true});
 expect(other).toEqual(subject(2) as never);
});

const digest="9".repeat(64);
test("run 14 gap: a loader entry that carries a grant is a door without the role in its argv, a granted worker and an ungranted entry are not",()=>{
 const [entry,worker,idle]=markWardenDoorsV1([subject(81304),{...subject(81305),kind:"pool-child"},{...subject(7),grantMegabytes:undefined}],[row(81304,`bun /x/${digest}.loader.js 9289 cache gc --area=graph-inference`),row(81305,"bun worker"),row(7,`bun /y/${digest}.loader.js repo run b`)]);
 expect(entry).toMatchObject({door:true,canCancel:false,canSuspend:true});
 expect(worker!.door).toBeUndefined();
 expect(idle!.door).toBeUndefined();
});
