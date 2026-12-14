import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, lstatSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import fixture from "./connected-generated-links.json";

test("captured generated links are omitted and ordinary links stay in the cut", async () => {
 if (process.platform === "win32") return;
 const sink=resolve(import.meta.dir,"🗑️generated");mkdirSync(sink,{recursive:true});
 const parent=mkdtempSync(join(sink,"links-")),live=join(parent,"live"),state=join(parent,"state"),db=new Database(":memory:");
 try {
  mkdirSync(live);writeFileSync(join(live,"target"),fixture.contents);
  for(const name of fixture.omitted){const path=join(live,name);mkdirSync(dirname(path),{recursive:true});symlinkSync(join(live,"target"),path);}
  symlinkSync("target",join(live,"ordinary"));
  const fileObserver=(root:string)=>({maximumFiles:2,async read(paths:readonly string[]){return paths.map(path=>({sha256:createHash("sha256").update(readFileSync(join(root,path))).digest("hex"),executable:(lstatSync(join(root,path)).mode&0o111)!==0}));}});
  const cut=await captureCheckoutSnapshotV1({workspace:live,state,entries:["package","ordinary","target"],omitGeneratedOutputLinks:true,settle:false,retention:{minimumFreeBytes:0,retained:2},fileObserver,environment:{SEMIO_LAND_CACHE:join(parent,"cache")}});
  const rows=readFileSync(join(cut.root,checkoutSnapshotProtocolV1().rowsName),"utf8");
  db.exec("create table rows(line text)");for(const line of rows.split("\n"))db.query("insert into rows values (?)").run(line);
  for(const path of fixture.omitted)expect((db.query("select count(*) as n from rows where substr(line,1,length(?1))=?1").get(`l\t${path}\t`) as {n:number}).n).toBe(0);
  for(const path of fixture.retained)expect((db.query("select count(*) as n from rows where substr(line,1,length(?1))=?1").get(`l\t${path}\t`) as {n:number}).n).toBe(1);
 } finally {db.close();rmSync(parent,{recursive:true,force:true});}
});
