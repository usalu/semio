import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,existsSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casPinDirectoryV1,readCasPinsV1} from "../🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const digest=(seed:string):string=>seed.repeat(64).slice(0,64);

test("a pin of a dead server generation expires at the next read and frees its digests, a live generation keeps its own",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cas-dead-pin-")),directory=casPinDirectoryV1(root);
 try{
  mkdirSync(directory,{recursive:true});
  const now=Date.now(),dead=join(directory,"remote-cache-live-97622.json"),live=join(directory,"remote-cache-live-own.json");
  writeFileSync(dead,JSON.stringify({version:1,holder:"remote-cache-live-97622",pid:2147483000,startMs:1,expiresAtMs:now+3600000,digests:[digest("a")]}));
  writeFileSync(live,JSON.stringify({version:1,holder:"remote-cache-live-own",...ownProcessIdentityV1(),expiresAtMs:now+3600000,digests:[digest("b")]}));
  const pins=await readCasPinsV1(root,now);
  expect([...pins.keys()]).toEqual([digest("b")]);
  expect(existsSync(dead)).toBe(false);expect(existsSync(live)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
