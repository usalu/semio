/** 🔐️ Snapshot and live workspaces use the same physical lease store without admitting caller symlinks. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {authorizerLeaseDirectoryV1} from "../🟦️.ts";
import {withResourceLeases} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

const area=mkdtempSync(join(tmpdir(),"snapshot-lease-"));
afterAll(()=>rmSync(area,{recursive:true,force:true}));

test("snapshot and live source roots use the physical machine lease store",async()=>{
 const live=join(area,"live"),snapshot=join(area,"snapshot"),state=join(live,".cache"),mount=join(state,"b","l","m"),linked=join(snapshot,".cache","b","l"),previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 mkdirSync(join(mount,"data"),{recursive:true});mkdirSync(linked,{recursive:true});symlinkSync(mount,join(linked,"m"),"junction");process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
 try{
  delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  expect(authorizerLeaseDirectoryV1(live)).toBe(join(mount,"data"));
  process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
  const directory=authorizerLeaseDirectoryV1(snapshot);
  expect(directory).toBe(join(mount,"data"));
  expect(authorizerLeaseDirectoryV1(live)).toBe(directory);
  const resources=[{resource:"snapshot-lease-test",mode:"exclusive" as const}],signal=new AbortController().signal;
  await withResourceLeases({directory,resources,signal},async()=>{});
  await expect(withResourceLeases({directory:join(linked,"m","data"),resources,signal},async()=>{})).rejects.toThrow(/Invalid lease store directory/u);
 }finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;}
});
