import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {probeAccessBlockV1,probeStallConsentV1} from "../../🔐️consent/🟨️.mjs";

const mac={platform:"darwin",home:"/Users/worker"},root="/Users/worker/Documents/semio";

test("a checkout that needs no consent is never touched",async()=>{
  let started=0;
  const spawnCounting=(()=>{started++;throw new Error("never");}) as never;
  expect(await probeAccessBlockV1(root,{platform:"linux",home:"/Users/worker",spawn:spawnCounting})).toEqual({state:"unprotected",folder:""});
  expect(await probeAccessBlockV1("/Users/worker/semio",{...mac,spawn:spawnCounting})).toEqual({state:"unprotected",folder:""});
  expect(started).toBe(0);
});

test("a child that answers is ok, a child that cannot start is ok, and a child parked in the kernel is waiting and is killed",async()=>{
  expect(await probeAccessBlockV1(root,{...mac,executable:"/usr/bin/true"})).toEqual({state:"ok",folder:"Documents"});
  expect(await probeAccessBlockV1(root,{...mac,spawn:(()=>{throw new Error("no fork");}) as never})).toEqual({state:"ok",folder:"Documents"});
  let child:ReturnType<typeof spawn>|undefined;
  const parked=(_executable:string,_args:string[],options:object)=>(child=spawn("/bin/sleep",["30"],options));
  const began=Date.now(),answer=await probeAccessBlockV1(root,{...mac,timeoutMilliseconds:300,spawn:parked as never});
  expect(answer).toEqual({state:"waiting",folder:"Documents",error:"no answer",place:root});expect(Date.now()-began).toBeLessThan(5000);
  await new Promise(done=>child!.once("exit",done));expect(child!.signalCode).toBe("SIGKILL");
});

test("the real blocking-call probe answers ok on a readable folder below a protected folder",async()=>{
  const home=mkdtempSync(join(tmpdir(),"access-block-")),checkout=join(home,"Documents","semio");
  try{
    mkdirSync(checkout,{recursive:true});
    expect(await probeAccessBlockV1(checkout,{platform:"darwin",home})).toEqual({state:"ok",folder:"Documents"});
    expect((await probeStallConsentV1(checkout,{platform:"darwin",home})).state).toBe("ok");
  }finally{rmSync(home,{recursive:true,force:true});}
});

test("the combined probe reports a refusal or a wait of either probe, the reading probe first, and stays ok otherwise",async()=>{
  const answer=(state:string,extra:object={})=>async()=>({state,folder:"Documents",...extra}) as never;
  expect(await probeStallConsentV1(root,{...mac,probe:answer("ok"),access:answer("ok")})).toEqual({state:"ok",folder:"Documents"});
  expect(await probeStallConsentV1(root,{...mac,probe:answer("ok"),access:answer("waiting",{place:root})})).toMatchObject({state:"waiting",place:root});
  expect(await probeStallConsentV1(root,{...mac,probe:answer("denied",{place:root+"/inner"}),access:answer("waiting")})).toMatchObject({state:"denied",place:root+"/inner"});
  expect(await probeStallConsentV1(root,{...mac,probe:answer("waiting"),access:answer("ok")})).toMatchObject({state:"waiting"});
  expect(await probeStallConsentV1("/Users/worker/semio",{...mac,probe:answer("denied"),access:answer("denied")})).toEqual({state:"unprotected",folder:""});
});
