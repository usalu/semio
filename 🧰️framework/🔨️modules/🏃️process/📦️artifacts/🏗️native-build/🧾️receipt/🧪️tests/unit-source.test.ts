import {hermeticScratchRootV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect,test} from "bun:test";
import {blake3} from "@noble/hashes/blake3.js";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import fixture from "./unit-source.json" with {type:"json"};
import {CargoProvenanceSessionV1,sharedProvenanceCustodyV1} from "../../🟦️.ts";
import {cargoDepInfoResolvedSourcesV1,cargoProvenancePhysicalControlV1} from "../🟦️.ts";

for(const one of fixture.cases)test(`a path dependency names its source ${one.name}`,async()=>{
 const home=hermeticScratchRootV1("native-build");if(!home)throw Error("Actual test artifact root required");
 const root=realpathSync(mkdtempSync(join(home,"unit-source-"))),folder=join(root,fixture.package),mirror=join(root,".cache/w/0123456789"),build=join(root,"build"),out=join(build,"prototype/build/value/first/out");
 try{
  for(const path of [folder,mirror,out])mkdirSync(path,{recursive:true});
  writeFileSync(join(mirror,".semio-mirror.json"),JSON.stringify({schema:"semio.cargo.closed-workspace-mirror/v1",root}));
  symlinkSync(join(root,"modules"),join(mirror,"modules"),process.platform==="win32"?"junction":"dir");
  const source=join(folder,"lib.rs"),manifest=join(folder,"Cargo.toml"),artifact=join(out,"out.wasm"),bytes=Buffer.from(fixture.source);
  writeFileSync(source,bytes);writeFileSync(manifest,'[package]\nname="value"\nversion="1.0.0"\n');writeFileSync(artifact,"artifact");
  writeFileSync(join(out,"out.d"),`${artifact}: ${one.spelled}\n# checksum:blake3=${Buffer.from(blake3(bytes)).toString("hex")} file_len:${bytes.length} ${one.spelled}\n`);
  const session=new CargoProvenanceSessionV1(sharedProvenanceCustodyV1(root,()=>cargoProvenancePhysicalControlV1({cancelled:()=>false,onProgress:()=>undefined})));
  const message={reason:"compiler-artifact",package_id:"path+file:///fixture#value@1.0.0",manifest_path:manifest,target:{name:"value",kind:["lib"],src_path:source},filenames:[artifact]};
  try{
   const staged=await session.write(join(root,"receipt.json"),{manifest:join(root,"Cargo.toml"),cwd:root,command:"cargo",args:["build","--profile","prototype"],buildDirectory:build,builtAtMs:Date.now(),status:0,cancelled:false,units:[{message,evidence:{version:1,kind:"discovery",paths:[],producer:null}}],buildScripts:[]},new Map(),join(root,"cargo-home"));
   const unit=staged.units[0]!;
   expect(unit.depInfo.map(row=>row.baseDirectory)).toEqual([dirname(manifest)]);
   expect(unit.inputs.map(row=>[resolve(row.path),row.sha256])).toEqual([[source,createHash("sha256").update(bytes).digest("hex")]]);
   expect(unit.depInfo.flatMap(cargoDepInfoResolvedSourcesV1)).toEqual([source]);
  }finally{await session.discard();}
 }finally{rmSync(root,{recursive:true,force:true});}
});
