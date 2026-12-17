import{readFileSync}from"node:fs";
import{resolve}from"node:path";
import{extendGuardedLaneRestartHoldV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

const workspace=process.cwd(),run="20261216T095500537Z-39975-z5iy2h",directory=resolve(workspace,".cache/f/runs",run),state=JSON.parse(readFileSync(resolve(directory,"run.json"),"utf8")),log=readFileSync(resolve(directory,"output.log"),"utf8"),now=Date.now(),old=1797418187611;
if(state.id!==run||state.pid!==39975||state.state!=="running"||!state.command.startsWith("repo capacity run --memory=3584 --cpu=1 --jobs=1 -- repo ./📜️script.ts dev playground bim")||!log.includes("[capacity] admitted command: 1 job(s), 3584 MB reserved")||log.includes("unit-cache attempt")||now<old-300000||now>=old)throw Error("The exact admitted serial request must still be preparing within the hold extension window");
const expected={workspace:"3f08bbea4d32",crateKey:"cd70a30f711a",origin:"96cefe29a29733db39b730f00909968dea84bb4486a13130344592878b45d9e4",session:"a3fba9d52db0.a5qk07h3wf",agent:"01a27c0e-4408-7b00-996a-6a1c70df8dd0",snapshotRoot:"/Users/ueli/.lv/o/3f08/c/2c410b0e7e21",holdUntilMs:old};
const until=extendGuardedLaneRestartHoldV1(resolve(workspace,".cache/b/r/m/u"),"p13768d",expected,now);
if(until===undefined)throw Error("Exact idle retained lane was not admitted for extension");
console.log(JSON.stringify({version:1,run,lane:"p13768d",oldHoldUntilMs:old,newHoldUntilMs:until,atMs:now}));
