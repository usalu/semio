import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import fixture from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🧫️fixtures/shared.json" with {type:"json"};
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1,machineSharedRootV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

const python=["python3","python"].find(name=>spawnSync(name,["-c","pass"]).status===0);
const oracleSource="import os,sys\nlive,path=sys.argv[2],sys.argv[3]\nok=live and os.path.isabs(live) and os.path.normpath(live)==live and any(path==prefix or path.startswith(prefix+'/') for prefix in sys.argv[4].split(','))\nok=ok and sys.argv[5]!='' and os.path.realpath(sys.argv[5])==os.path.realpath(sys.argv[1])\nprint(live if ok else sys.argv[1])";

for(const row of fixture)test("shared store root of a lane: "+row.name,()=>{
 const environment={...row.live===null?{}:{SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:row.live},...row.snapshot===null?{}:{SEMIO_WORKSPACE_ROOT:row.snapshot}};
 if(row.root===null){expect(()=>machineSharedRootV1(row.workspace,row.segments,environment)).toThrow(/names neither the snapshot nor its workspace.* \/ .*nennt aber weder den Schnitt/u);return;}
 expect(machineSharedRootV1(row.workspace,row.segments,environment)).toBe(row.root);
 if(python)expect(spawnSync(python,["-I","-c",oracleSource,row.workspace,row.live??"",row.segments.join("/"),MACHINE_STATE_PROTOCOL_V1.shared.prefixes.join(","),row.snapshot??""],{encoding:"utf8"}).stdout.trim()).toBe(row.root);
});

test("machinePathV1 puts the lease store of a lane under its live root, never the lane's linked copy",()=>{
 const names=["SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_WORKSPACE_ROOT"] as const,before=names.map(name=>process.env[name]),lane="/lanes/a/s/repo-1";
 try{
  process.env.SEMIO_WORKSPACE_ROOT=lane;
  process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT="/live/semio";
  expect(machinePathV1(lane,".cache/b/l/m/data")).toBe(join("/live/semio",".cache/b/l/m/data"));
  expect(machinePathV1(lane,".cache/b/g")).toBe(join(lane,".cache/b/g"));
 }finally{names.forEach((name,at)=>{const value=before[at];if(value===undefined)delete process.env[name];else process.env[name]=value;});}
});
