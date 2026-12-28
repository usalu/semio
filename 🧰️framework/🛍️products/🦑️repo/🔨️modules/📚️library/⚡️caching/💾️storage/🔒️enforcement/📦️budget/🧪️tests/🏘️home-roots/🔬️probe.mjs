import {mkdirSync,readFileSync,readdirSync,renameSync,rmSync,unlinkSync} from "node:fs";
import {rm} from "node:fs/promises";
import {join} from "node:path";

const [root,data]=process.argv.slice(2),fixture=JSON.parse(readFileSync(data,"utf8")),at=word=>typeof word==="string"?join(root,word):word;
if(!root.includes("home-roots-"))throw Error("an invented folder only / nur ein erfundener Ordner");
const {guardLiveStateV1}=await import("../../🚧️fence/🟨️.mjs");
guardLiveStateV1([at(fixture.checkout)],process.env,{account:()=>at(fixture.account)});
const fs=await import("node:fs"),promises=await import("node:fs/promises"),{cacheRunnerPortsV1,removeCacheTreeV1}=await import("../../../../../../🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts");
const ports=cacheRunnerPortsV1({signal:new AbortController().signal,progress:async()=>{},exclusive:async()=>undefined});
const calls={rmSync:fs.rmSync,unlinkSync:fs.unlinkSync,renameSync:fs.renameSync,"promises.rm":promises.rm,collect:path=>removeCacheTreeV1(path,ports,"probe")};
const attempt=async work=>{try{await work();return "done";}catch(error){return error.code==="SEMIO_LIVE_STATE"?error.message:"failed "+error.message;}};
const out={cases:[]};
for(const row of fixture.cases)out.cases.push(await attempt(()=>calls[row.call](...row.arguments.map(at))));
const code=`require("fs").rmSync(${JSON.stringify(at("account/.l/3f08/pool-2/their/file"))})`;
for(const [name,command] of [["bun",[process.execPath,"-e",code]],["node",["node","-e",code]]]){
 const run=Bun.spawnSync(command,{env:{...process.env,HOME:at("elsewhere")}});
 out[name]={exit:run.exitCode,said:String(run.stderr)};
}
process.stdout.write(JSON.stringify(out));
