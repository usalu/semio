import {test} from "node:test";
import assert from "node:assert/strict";
import {politeImageRunnerV1} from "./overlay-detach-guard.mjs";
test("runner permits only exact census and one verified polite device",async()=>{
 const calls=[],runner=politeImageRunnerV1("/dev/disk32",async(program,args)=>{calls.push([program,args]);return "ok";});
 assert.equal(await runner("/usr/bin/hdiutil",["info","-plist"]),"ok");assert.equal(await runner("/usr/bin/hdiutil",["detach","/dev/disk32"]),"ok");
 for(const [program,args] of [["/usr/bin/hdiutil",["detach","-force","/dev/disk32"]],["/usr/bin/hdiutil",["detach","/dev/disk24"]],["/usr/bin/hdiutil",["attach","x"]],["/bin/other",["info","-plist"]]])await assert.rejects(runner(program,args),/Exact polite image command required/);
 assert.equal(calls.length,2);
});
