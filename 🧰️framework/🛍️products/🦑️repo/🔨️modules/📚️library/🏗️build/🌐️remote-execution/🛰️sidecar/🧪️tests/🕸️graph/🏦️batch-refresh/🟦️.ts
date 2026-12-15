/** 🏦️ Law: the background refresh the graph server starts for itself runs as batch work, so its farm is planned from its own grant and the gate lets foreground work pass it; a read that answers a request, and a person who runs `repo show projects` directly, stay foreground (no priority is named).
 * @see ../../../🕸️graph/🔭️read/🟦️.ts `graphReadEnvironmentV1` */
import{afterAll,expect,test}from"bun:test";
import{chmodSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{hostEnvironmentPriorityV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import{wantedServerPolicyV1}from"../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import{inferGraphReadV1}from"../../../🕸️graph/🔭️read/🟦️.ts";

const made:string[]=[];
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});
const policy={...wantedServerPolicyV1,inferStallMilliseconds:600000,watchMilliseconds:40,readBeatMilliseconds:50,readPollMilliseconds:40};
const run=async(reason:"request"|"refresh",environment:Record<string,string>={})=>{
 const dir=mkdtempSync(join(tmpdir(),"graph-read-batch-"));made.push(dir);const repo=join(dir,"repo"),seen=join(dir,"seen");
 writeFileSync(repo,`#!/bin/sh\nenv > "${seen}"\nexit 0\n`);chmodSync(repo,0o755);
 const result=await inferGraphReadV1({command:repo,cwd:tmpdir(),environment,reason,signal:undefined,language:"en",directory:join(dir,"read"),policy});
 expect(result.ok).toBe(true);
 return Object.fromEntries(readFileSync(seen,"utf8").split("\n").filter(line=>line.includes("=")).map(line=>[line.slice(0,line.indexOf("=")),line.slice(line.indexOf("=")+1)]));
};

test("the refresh child carries priority batch, as the capacity gate and the farm plan read it, whatever the server's own environment says",async()=>{
 for(const environment of[{},{SEMIO_HOST_CAPACITY_PRIORITY:"interactive"}] as Record<string,string>[])expect(hostEnvironmentPriorityV1(await run("refresh",environment))).toBe("batch");
},60000);

test("a read that answers a request names no priority, so the person who asked stays foreground",async()=>{
 expect(hostEnvironmentPriorityV1(await run("request"))).toBeUndefined();
},60000);
