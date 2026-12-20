/** 🧲️ Contract: a snapshot root run binds the paths of the live tree to its immutable lane, so the implementation stamps and the projection sources it compares are its own and a landing in the live tree never makes it stale; a live run, a digest run and a foreign workspace stay on the live tree. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {createFormatStampsV1,formatStampProtocolV1} from "../../../🧷️format-stamps/🟨️.mjs";
import {isSnapshotLaneRootV1,laneBoundPathV1} from "../🟨️.mjs";
import policy from "../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const scratches:string[]=[];
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const oracle=JSON.parse(spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as string[];
const scratch=()=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"lane-")));scratches.push(path);return path;};
const receipt=(directory:string,mode:string,live:string,snapshotRoot:string)=>{const file=join(directory,"receipt-"+mode+".json");writeFileSync(file,JSON.stringify({mode,liveRoot:live,snapshotRoot}));return file;};
const environmentOf=(directory:string,mode:string):Record<string,string>=>{
 const {live,snapshot}=fixture.lane;
 if(mode==="none")return {};
 return {[policy.environment.receipt]:receipt(directory,mode,live,snapshot),SEMIO_WORKSPACE_ROOT:mode==="foreign"?"/elsewhere":snapshot};
};

test("the snapshot root predicate admits only the lane named by the receipt and workspace",()=>{
 const environment=environmentOf(scratch(),"root");
 const {live,snapshot}=fixture.lane;
 expect(isSnapshotLaneRootV1(snapshot,environment)).toBe(true);
 expect(isSnapshotLaneRootV1(live,environment)).toBe(false);
 expect(isSnapshotLaneRootV1(snapshot,{...environment,SEMIO_WORKSPACE_ROOT:live})).toBe(false);
 expect(laneBoundPathV1(live,{...environment,SEMIO_WORKSPACE_ROOT:live})).toBe(live);
 expect(isSnapshotLaneRootV1(snapshot,environmentOf(scratch(),"digest"))).toBe(false);
});

fixture.paths.forEach((row,index)=>test(row.name+" as an independent pathlib oracle binds it",()=>{
 const bound=laneBoundPathV1(row.path,environmentOf(scratch(),row.mode));
 expect(bound).toBe(row.bound);expect(bound).toBe(oracle[index]!);
}));

const write=(path:string,stamp:string)=>{writeFileSync(path+".tmp",JSON.stringify({f:{stamp}}));renameSync(path+".tmp",path);};
const world=()=>{
 const directory=scratch(),live=join(directory,"live"),lane=join(directory,"lane");
 for(const root of [live,lane]){mkdirSync(root);write(join(root,"s.json"),"A");}
 const table={...formatStampProtocolV1(),stamps:[{id:"p.format",schema:"s.json",pointer:"/f/stamp"}],resources:[]};
 return {directory,live,lane,table};
};

test("a root run stays current when the live tree moves its stamps, because it compares its own lane",()=>{
 const {directory,live,lane,table}=world();
 const environment={...environmentOf(directory,"root"),SEMIO_LANGUAGE:"en",[policy.environment.receipt]:receipt(directory,"root",live,lane),SEMIO_WORKSPACE_ROOT:lane};
 const registry=createFormatStampsV1({base:live,table:table as never,environment});registry.declare("p.format",{f:{stamp:"A"}});
 write(join(live,"s.json"),"B");
 expect(registry.moved(["p.format"])).toEqual([]);
 write(join(lane,"s.json"),"C");
 expect(registry.moved(["p.format"]).map(row=>row.live)).toEqual(["C"]);
});

test("a live run still becomes stale when the live tree moves its stamps",()=>{
 const {live,table}=world(),registry=createFormatStampsV1({base:live,table:table as never,environment:{SEMIO_LANGUAGE:"en"}});
 registry.declare("p.format",{f:{stamp:"A"}});
 write(join(live,"s.json"),"B");
 expect(registry.moved(["p.format"]).map(row=>row.live)).toEqual(["B"]);
});
