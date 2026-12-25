import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {dependencyStoreDirectoryV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("the collector works on the dependency store of the declared machine state",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"dependency-store-"))),before=process.env.SEMIO_MACHINE_STATE_DIRECTORY,live=process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];
 try{
  delete process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];
  mkdirSync(join(base,"checkout",".cache"),{recursive:true});mkdirSync(join(base,"state"));
  for(const row of fixture.rows){
   if(row.declared===null)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=join(base,...row.declared.split("/"));
   const actual=dependencyStoreDirectoryV1(join(base,"checkout"),fixture.partitionDirectory),oracle=spawnSync("python3",["-I","-c","import pathlib,sys;print(pathlib.PurePath(*sys.argv[1:]),end='')",base,...row.expected],{encoding:"utf8"});
   expect({id:row.id,path:actual}).toEqual({id:row.id,path:oracle.stdout});
  }
 }finally{if(before===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=before;if(live!==undefined)process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment]=live;rmSync(base,{recursive:true,force:true});}
});
