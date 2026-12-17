/** 🚫️ Contract: a snapshot taken to build from source leaves out the declared generated output directories (build output, virtual environments) and nothing else, so it copies the sources only; the verdict equals an independent computation and the declared shapes name no tracked path.
 * @see ../🟦️.ts
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {captureCheckoutSnapshotV1,checkoutSnapshotProtocolV1} from "../../🟦️.ts";
import {generatedOutputDirectoryV1} from "../🟦️.ts";
import fixture from "./🔣️.json";

test("the verdict of every path equals an independent computation (oracle: Python)",()=>{
 const python=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const expected=JSON.parse(python.stdout) as boolean[];
 expect(fixture.paths.map(row=>generatedOutputDirectoryV1(row.path,fixture.shapes))).toEqual(expected);
 expect(fixture.paths.map(row=>row.omitted)).toEqual(expected);
});

test("a build-from-source capture copies sources and leaves generated output directories out, any other capture keeps them",async()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"checkout-generated-"))),live=join(scratch,"live");
 const shape=checkoutSnapshotProtocolV1().generatedOutputDirectories[3]!;
 const output=join(live,"src",shape[0]!,"x",shape[2]!);
 try{
  mkdirSync(output,{recursive:true});mkdirSync(join(live,"src",".venv"));
  writeFileSync(join(output,"big.wasm"),"wasm");writeFileSync(join(live,"src",".venv","lib"),"venv");writeFileSync(join(live,"src","a.ts"),"a");
  const options=(name:string,more:Record<string,unknown>)=>({workspace:live,state:join(scratch,name+"-state"),environment:{SEMIO_LAND_CACHE:join(scratch,name),SEMIO_LANGUAGE:"en"},entries:["src"],settle:false as const,retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0},...more});
  const lean=await captureCheckoutSnapshotV1(options("lean",{omitGeneratedOutputs:true}));
  const full=await captureCheckoutSnapshotV1(options("full",{}));
  expect([lean.files,full.files]).toEqual([1,3]);
  expect(existsSync(join(lean.root,"src","a.ts"))).toBe(true);
  expect(existsSync(join(lean.root,"src",shape[0]!,"x",shape[2]!,"big.wasm"))).toBe(false);
  expect(existsSync(join(full.root,"src",shape[0]!,"x",shape[2]!,"big.wasm"))).toBe(true);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});
