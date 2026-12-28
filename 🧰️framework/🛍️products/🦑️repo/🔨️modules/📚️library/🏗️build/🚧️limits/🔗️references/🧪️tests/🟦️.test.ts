import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync,mkdirSync,rmSync,writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import fixtures from "./cases.json" with {type:"json"};
import { referenceCheckV1 } from "../🟦️.ts";

test.each(fixtures)("$id", row=>{
 const area=mkdtempSync(join(tmpdir(),"semio-limits-refs-"));
 const put=(path:string,value:string)=>writeFileSync(join(area,path),value);
 try {
  for(const name of ["alpha","beta"])mkdirSync(join(area,name));
  put("Cargo.toml",'[workspace]\nmembers=["alpha","beta"]\nresolver="2"\n');
  put("Cargo.lock", 'version = 4\n\n[[package]]\nname = "semio-alpha"\nversion = "0.1.0"\n\n[[package]]\nname = "semio-beta"\nversion = "0.1.0"\n');
  put("alpha/Cargo.toml",'[package]\nname="semio-alpha"\nversion="0.1.0"\n[lib]\npath="lib.rs"\n');
  put("beta/Cargo.toml",'[package]\nname="semio-beta"\nversion="0.1.0"\n[lib]\npath="lib.rs"\n'+(row.dependency?'[dependencies]\nsemio-alpha={path="../alpha"}\n':""));
  put("alpha/lib.rs",row.alpha);
  put("beta/lib.rs",row.beta);
  const base="base" in row&&row.base!==undefined?new Map([["alpha/lib.rs",new TextEncoder().encode(row.base)]]):undefined;
  const observed=referenceCheckV1(area,row.paths,{},undefined,base).findings.map(({code,file,item})=>[code,file,item]);
  expect(observed).toEqual(row.expected);
  using db=new Database(":memory:");
  expect(db.query(`select count(*)=count(distinct value) as unique_rows from json_each(?1)`).get(JSON.stringify(observed))).toEqual({unique_rows:1});
 } finally { rmSync(area,{recursive:true}); }
});
