import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join} from "node:path";
import {snapshotBaseV1} from "../../🪨️lane-store/🟦️.ts";

test.skipIf(process.platform==="win32")("the snapshot folder of a checkout lies below the home the caller names, and below the home of the process without one",async()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"snapshot-home-"))),given=join(scratch,"given"),root=join(scratch,"checkout");
 for(const directory of[given,root])mkdirSync(directory);
 try{
  expect((await snapshotBaseV1(root,{},undefined,given)).startsWith(join(given,".l")+"/")).toBe(true);
  expect((await snapshotBaseV1(root,{})).startsWith(join(homedir(),".l")+"/")).toBe(true);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});
