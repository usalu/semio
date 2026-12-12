import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,realpathSync,writeFileSync,rmSync,linkSync,unlinkSync} from "node:fs";
import {dirname,join} from "node:path";
import {tmpdir} from "node:os";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1,withExistingCheckoutSnapshotV1} from "../🟦️.ts";
import fixture from "./existing-ledger-hash.json";

test("existing checkout hashes bounded physical ledger without a ledger-sized allocation",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
 const base=realpathSync(mkdtempSync(join(output,"existing-ledger-"))),live=join(base,"live"),old=process.env.SEMIO_LAND_CACHE;
 process.env.SEMIO_LAND_CACHE=join(base,"land");mkdirSync(live);
 const id=checkoutSnapshotIdV1(fixture.sha256),root=join(checkoutSnapshotBaseV1(live),id),protocol=checkoutSnapshotProtocolV1();
 mkdirSync(dirname(root),{recursive:true});mkdirSync(root);
 const ledger=join(root,protocol.rowsName);
 writeFileSync(ledger,fixture.byte.repeat(fixture.length));
 writeFileSync(join(root,protocol.receiptName),JSON.stringify({version:1,origin:live,digest:fixture.sha256,files:0,links:0,bytes:0}));
 const original=Buffer.alloc;let full=0,entered=0;
 Buffer.alloc=((...args:Parameters<typeof Buffer.alloc>)=>{if(args[0]===fixture.length)full++;return original(...args);}) as typeof Buffer.alloc;
 try{
  await withExistingCheckoutSnapshotV1(live,root,new AbortController().signal,async held=>{entered++;expect(held.digest).toBe(fixture.sha256);});
  expect(entered).toBe(1);expect(full).toBe(0);
  writeFileSync(ledger,fixture.changedByte.repeat(fixture.length));
  await expect(withExistingCheckoutSnapshotV1(live,root,new AbortController().signal,async()=>{entered++;})).rejects.toThrow();
  writeFileSync(ledger,fixture.byte.repeat(fixture.length));
  const other=join(root,"hardlink");linkSync(ledger,other);
  await expect(withExistingCheckoutSnapshotV1(live,root,new AbortController().signal,async()=>{entered++;})).rejects.toThrow();
  unlinkSync(other);const cancelled=new AbortController();cancelled.abort();
  await expect(withExistingCheckoutSnapshotV1(live,root,cancelled.signal,async()=>{entered++;})).rejects.toThrow();
  expect(entered).toBe(1);
 }finally{Buffer.alloc=original;if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(root,{recursive:true,force:true});rmSync(base,{recursive:true,force:true});}
},30000);
