/** ⏳️ Contract: the compiler writers around the inputs of a build pass on whether the build asked to be repeated when its wait for image room ends, and the component driver asks for its scheduler prerequisite and its compiler inputs. Doubles only.
 * @see ../../🟦️.ts
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {repositoryCargoCompilerInputsV1} from "../../🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};
import {createCompilerRoomBuildV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/⏳️room/🟦️.ts";

test("the writer of a build's compiler inputs asks exactly when the build does",async()=>{
 for(const row of corpus.cases){
  const seen:unknown[]=[],control={} as never,storage={} as never,build=resolve("build"),room=createCompilerRoomBuildV1();
  const inputs=repositoryCargoCompilerInputsV1({workspace:resolve("w"),sourceRoot:resolve("w"),invocation:{} as never,consumption:{kind:"compiler",producer:"artifact",operation:"build"} as never,control,storage,network:{} as never,...row.asks?{repeats:room}:{}},{
   requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},requireNativeStorageReservationV1:()=>{},machinePathV1:()=>resolve("leases"),repositoryCargoManifestArgumentsV1:(_:unknown,__:unknown,args:readonly string[])=>[...args],
   withCompilerWorkspaceSharedWriteV1:(async(_storage:unknown,_leases:unknown,_control:unknown,_body:unknown,operation:unknown,request:unknown)=>{seen.push([operation,request]);return "written";}) as never,
   withRepositoryCargoInputsV1:(async(request:{repeats?:unknown;manifest:string;cwd:string},body:(view:unknown)=>Promise<unknown>)=>{seen.push(request.repeats===room);return body({selections:[{manifest:resolve(request.manifest),cwd:resolve(request.cwd),arguments:[]}],environment:{},control,recheck:async()=>{}});}) as never} as never);
  await inputs({manifest:resolve("m/Cargo.toml"),cwd:resolve("m"),arguments:[],environment:{CARGO_BUILD_BUILD_DIR:build},control} as never,async view=>view.writer!(control,async()=>"body"));
  expect(seen,row.name).toEqual([row.asks,["compiler",row.asks?{repeats:room}:{}]]);
 }
});

test("the driver asks for its scheduler prerequisite and compiler inputs, and the preparation hands it on to its writer",()=>{
 const library=join(import.meta.dir,"..","..",".."),read=(...path:string[])=>readFileSync(join(...path),"utf8");
 const driver=read(library,"..","..","..","..","..","💻️os","🔨️modules","🔌️plugin","🏗️build","🧩️driver-stages","🟦️.ts");
 expect(driver).toContain("store,sourceRoot,undefined,{},{repeats:room});");
 expect(driver).toContain("repositoryCargoCompilerInputsV1({repeats:room,");
 expect(driver).toContain("const room=createCompilerRoomBuildV1(),run=");
 expect(driver).toContain("options={...options,room:options.room??createCompilerRoomBuildV1()};");
 expect(read(library,"..","..","..","..","..","💻️os","🔨️modules","🔌️plugin","📦️model","🟦️.ts")).toContain("options.room?{repeats:options.room}:{}");
 const helpers=read(library,"🧰️native-helpers","🟦️.ts");
 expect(helpers).toContain("...asks.repeats?{repeats:asks.repeats}:{}};");
 expect(helpers).toContain(',"compiler",asks.repeats?{repeats:asks.repeats}:{})');
 expect(read(library,"📥️dependencies","🟦️.ts")).toContain('"compiler",options.repeats?{repeats:options.repeats}:{}),');
});
