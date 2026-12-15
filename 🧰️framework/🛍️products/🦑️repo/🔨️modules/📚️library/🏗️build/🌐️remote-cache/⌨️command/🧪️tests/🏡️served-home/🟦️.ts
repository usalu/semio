/** 🏡️ Contract: the flagless commands work on the store the machine serves: a machine that is the group server serves the fleet area of the group store (with the budget of that area), any other machine the directory of the policy, and an asked-for directory always wins. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute,join,resolve} from "node:path";
import {cacheAreaHomeV1} from "../../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {readRemoteCachePolicyV1} from "../../../🟦️.ts";
import {remoteCacheDirectoryV1,remoteCacheServedHomeV1} from "../../🟦️.ts";

const scratch:string[]=[],root=(machine?:Readonly<Record<string,string>>)=>{const path=mkdtempSync(join(tmpdir(),"rcache-home-"));scratch.push(path);if(machine!==undefined){mkdirSync(join(path,".cache","f"),{recursive:true});writeFileSync(join(path,".cache","f","machine.json"),JSON.stringify(machine));}return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const policy=readRemoteCachePolicyV1().server,absolute=(base:string,path:string)=>isAbsolute(path)?path:resolve(base,path);

test("a machine that is not the group server serves the directory of the policy with the ceiling of the policy sizing, and an asked-for directory wins",async()=>{
 const plain=root(),member=root({originId:"g1-m01",groupId:"g1",storeRoot:"/store"});
 for(const path of [plain,member])expect(await remoteCacheServedHomeV1(path)).toEqual({directory:absolute(path,policy.directory),maximumBytes:policy.sizing.maximumBytes});
 expect(await remoteCacheServedHomeV1(plain,"elsewhere")).toEqual({directory:join(plain,"elsewhere"),maximumBytes:policy.sizing.maximumBytes});
 expect(await remoteCacheDirectoryV1(member,"/absolute/place")).toBe("/absolute/place");
});

test("the group server serves the fleet area of the group store with the opening ceiling of the sizing (the derived size follows the disk), the same home the cache sidecar opens",async()=>{
 const server=root({originId:"g1-server",groupId:"g1",storeRoot:"/store"}),expected=(()=>{try{return cacheAreaHomeV1(server,policy.fleetArea);}catch(error){return error as Error;}})();
 if(expected instanceof Error){await expect(remoteCacheServedHomeV1(server)).rejects.toThrow(expected.message);return;}
 expect(await remoteCacheServedHomeV1(server)).toEqual({directory:expected.directory,maximumBytes:policy.sizing.maximumBytes});
 expect((await remoteCacheServedHomeV1(server)).directory).not.toBe(absolute(server,policy.directory));
});
