import {expect,test} from "bun:test";
import {poolV1} from "../../🟦️.ts";

test("bounded independent retention work drains before an error returns",async()=>{
 const started=Promise.withResolvers<void>(),fail=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const entered:number[]=[],completed:number[]=[];let settled=false;
 const result=poolV1([0,1,2,3,4,5],3,async item=>{
  entered.push(item);if(entered.length===3)started.resolve();
  if(item===0){await fail.promise;throw Error("cancelled");}
  await release.promise;completed.push(item);
 });
 const outcome=result.then(()=>{settled=true;return undefined;},error=>{settled=true;return error;});
 await started.promise;expect(entered).toEqual([0,1,2]);
 fail.resolve();await new Promise<void>(resolve=>setImmediate(resolve));
 expect(settled).toBe(false);expect(entered).toEqual([0,1,2]);
 release.resolve();
 expect(await outcome).toBeInstanceOf(Error);expect((await outcome as Error).message).toBe("cancelled");
 expect(completed.sort()).toEqual([1,2]);expect(entered).toEqual([0,1,2]);
});
