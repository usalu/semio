import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {join,dirname} from "node:path";
import {requireServeInstanceProjectedPathsV1,serveInstanceEnvironmentV1,serveInstanceLayoutV1,serveInstanceRootsV1} from "../🟦️.ts";
import fixture from "./sourcing-paths.json" with {type:"json"};

test("cut scoped Sourcing instance and staging paths fit both path budgets",()=>{
 const previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY,scope=process.env.SEMIO_MACHINE_STATE_SCOPE;
 process.env.SEMIO_MACHINE_STATE_DIRECTORY="/Users/ueli/Library/Caches/semio/state/3f08bbea";process.env.SEMIO_MACHINE_STATE_SCOPE="products";
 try{
  const workspace=process.cwd(),cut={version:1 as const,sourceDigest:fixture.sourceDigest};
  const instance=serveInstanceLayoutV1(workspace,"actual-sourcing-owner","sourcing","prototype",cut);
  expect(serveInstanceRootsV1(workspace,"prototype",serveInstanceEnvironmentV1(instance),cut)).toEqual({moduleRoot:instance.modules,activationRoot:instance.activation,extensionsRoot:instance.extensions});
  const plain=serveInstanceLayoutV1(workspace,"actual-sourcing-owner","sourcing","prototype");
  const release=serveInstanceLayoutV1(workspace,"actual-sourcing-owner","sourcing","release",cut);
  const other=serveInstanceLayoutV1(workspace,"actual-sourcing-owner","sourcing","prototype",{version:1,sourceDigest:"b".repeat(64)});
  expect(new Set([instance.root,plain.root,release.root,other.root]).size).toBe(4);
  expect(serveInstanceRootsV1(workspace,"release",serveInstanceEnvironmentV1(release),cut)?.moduleRoot).toBe(release.modules);
  expect(()=>serveInstanceRootsV1(workspace,"prototype",serveInstanceEnvironmentV1(release),cut)).toThrow();
  const db=new Database(":memory:");
  try{for(const root of [instance.modules,instance.extensions,join(dirname(instance.extensions),fixture.temporaryDirectory)])for(const relative of fixture.relativePaths){const path=join(root,relative);const bytes=(db.query("select length(cast(? as blob)) as n").get(path) as {n:number}).n;expect(bytes).toBe(Buffer.byteLength(path));expect(path.length).toBeLessThanOrEqual(fixture.maximum);expect(bytes).toBeLessThanOrEqual(fixture.maximum);}}finally{db.close();}
 }finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;if(scope===undefined)delete process.env.SEMIO_MACHINE_STATE_SCOPE;else process.env.SEMIO_MACHINE_STATE_SCOPE=scope;}
});

test("projected copies refuse overlong and escaping paths before writes",()=>{
 expect(()=>requireServeInstanceProjectedPathsV1(["/tmp/instance"],["ok/file.wasm"])).not.toThrow();
 expect(()=>requireServeInstanceProjectedPathsV1(["/tmp/instance"],["../escape"])).toThrow();
 expect(()=>requireServeInstanceProjectedPathsV1(["/tmp/instance"],["x".repeat(250)])).toThrow();
});
