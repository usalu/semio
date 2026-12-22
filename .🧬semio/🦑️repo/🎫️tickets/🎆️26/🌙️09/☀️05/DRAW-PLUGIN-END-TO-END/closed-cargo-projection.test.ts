import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, mkdirSync, writeFileSync, symlinkSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { projectClosedCargoSourceV1, invocationProvenanceLeavesV1, componentProvenanceFromClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import { rebaserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🔌️invocation/🟦️.ts";
import fixture from "./closed-cargo-projection.json";
test("issued workspace projection binds physical identity and deduplicates rows", () => {
 const root=mkdtempSync(join(import.meta.dir,"🗑️generated","projection-"));
 try {
  mkdirSync(join(root,"src"),{recursive:true}); mkdirSync(join(root,".cache/w/issued"),{recursive:true}); mkdirSync(join(root,"other"),{recursive:true});
  writeFileSync(join(root,"src/a.rs"),fixture.content); writeFileSync(join(root,"other/a.rs"),fixture.content);
  symlinkSync(join(root,"src"),join(root,".cache/w/issued/src"),process.platform==="win32"?"junction":"dir");
  const prefix=join(root,".cache/w/issued"), closing={text:(s:string)=>{const r=rebaserV1(prefix,root);return r.push(s)+r.flush();}};
  const db=new Database(":memory:"); db.run("CREATE TABLE expected(path TEXT PRIMARY KEY, digest TEXT NOT NULL)");
  for(const item of fixture.cases){ const got=projectClosedCargoSourceV1(join(root,item.input),{repository:root} as any,closing); expect(got).toBe(join(root,item.expected)); db.run("INSERT OR IGNORE INTO expected VALUES (?,?)",[got,"abc"]); }
  expect(db.query("SELECT COUNT(*) AS n FROM expected").get()).toEqual({n:1});
  const roots={repository:root,build:join(root,"build"),cargoHome:join(root,"cargo")};
  const unit={message:{package_id:"a",target:{name:"a",kind:["lib"]},manifest_path:join(root,"src/Cargo.toml"),filenames:[]},observedAtMs:1,depInfo:[],inputs:[{path:join(prefix,"src/a.rs"),kind:"file" as const,sha256:"1".repeat(64)}],artifacts:[]};
  const observed={units:[unit],buildResources:[]};
  const raw=invocationProvenanceLeavesV1(observed,"wasm32",roots), projected=invocationProvenanceLeavesV1(observed,"wasm32",roots,closing);
  expect([...projected.leaves]).toEqual([...raw.leaves]);
  expect([...projected.sources.values()][0]).toEqual([["src/a.rs","1".repeat(64)]]);

  expect(()=>projectClosedCargoSourceV1(join(root,"other/a.rs"),{repository:root} as any,{text:()=>join(root,"src/a.rs")})).toThrow();
  expect(()=>projectClosedCargoSourceV1(join(root,"src/a.rs"),{repository:root} as any,{text:()=>resolve(root,"../escape")})).toThrow();
  rmSync(join(root,".cache/w/issued/src")); symlinkSync(join(root,"other"),join(root,".cache/w/issued/src"),process.platform==="win32"?"junction":"dir");
  expect(()=>projectClosedCargoSourceV1(join(prefix,"src/a.rs"),{repository:root} as any,closing)).toThrow();
  const leaves=new Map([["a","leaf"],["b","leaf"]]),sources=new Map([["a",[[ "src/a.rs","one" ]]],["b",[[ "src/a.rs","two" ]]]]) as any;
  expect(()=>componentProvenanceFromClosureV1(new Set(["a","b"]),leaves,sources)).toThrow();
  db.close();
 } finally { rmSync(root,{recursive:true,force:true}); }
});
