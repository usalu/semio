import {expect,test} from "bun:test";
import {nativeImageSparseGrowHostShortV1} from "../../🤫️silence/🟦️.ts";

test("only status 22 and a measured host shortage translate the grow error",()=>{
 const status=(n:number)=>Error(`/usr/bin/hdiutil resize exited with status ${n} signal null`);
 for(const [error,free,target,want] of [[status(22),99,100,true],[status(22),100,100,false],[status(35),99,100,false],[Error("bad"),99,100,false],[status(22),NaN,100,false],[status(22),-1,100,false],[status(22),99,Infinity,false]] as const)expect(nativeImageSparseGrowHostShortV1(error,free,target)).toBe(want);
});
