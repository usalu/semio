/** 🛜️ Contract: the server of a mounted store is read from the mount table and probed with a time limit. Vectors are shared with the Rust twin and derived by an independent Python oracle.
 * @see ./🧫️fixtures/mounts.tsv
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {createServer} from "node:net";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {mountedStoreServerV1,storeServerAnswersV1} from "../🟦️.ts";

const rows=readFileSync(new URL("./🧫️fixtures/mounts.tsv",import.meta.url),"utf8").trimEnd().split("\n").map(row=>row.split("\t"));

test("the server of a mount is read like the oracle reads it",()=>{
 const done=Bun.spawnSync([requireTestToolV1("python"),"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);
 expect(done.exitCode).toBe(0);
 expect(new TextDecoder().decode(done.stdout).trimEnd().split("\n")).toEqual(rows.map(row=>row[2]!));
 expect(rows.map(([store,line])=>{const found=mountedStoreServerV1(store!,line!);return found?`${found.host} ${found.port}`:"-";})).toEqual(rows.map(row=>row[2]!));
});

test("a listening server answers and a closed one does not",async()=>{
 const server=createServer();
 await new Promise<void>(done=>server.listen(0,"127.0.0.1",done));
 const port=(server.address() as {port:number}).port;
 expect(await storeServerAnswersV1({host:"127.0.0.1",port})).toBe(true);
 await new Promise(done=>server.close(done));
 expect(await storeServerAnswersV1({host:"127.0.0.1",port})).toBe(false);
});
