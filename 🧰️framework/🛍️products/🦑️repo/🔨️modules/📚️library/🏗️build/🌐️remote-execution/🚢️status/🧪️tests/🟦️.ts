import {expect,test} from "bun:test";
import {readFleetCacheFactsV1} from "../🟦️.ts";

test("signed cache refusals remain distinguishable from measured zero counters",async()=>{
 const reset=await readFleetCacheFactsV1(async()=>{throw new TypeError("connection reset");});
 expect(reset).toEqual({facts:{},fault:{kind:"unavailable"}});
 const refused=await readFleetCacheFactsV1(async()=>new Response(null,{status:403}));
 expect(refused).toEqual({facts:{},fault:{kind:"http",status:403}});
 const invalid=await readFleetCacheFactsV1(async()=>Response.json({counters:[]}));
 expect(invalid).toEqual({facts:{},fault:{kind:"malformed"}});
 const answer=await readFleetCacheFactsV1(async()=>Response.json({counters:{ac:{hits:0,misses:0,puts:0},cas:{hits:2,misses:1,puts:4}},claims:{active:1,waiting:2,oldestSeconds:10}}));
 expect(answer).toEqual({facts:{cache:{hits:2,misses:1,puts:4},claims:{active:1,waiting:2,oldestSeconds:10}}});
});
