import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./flow-source-limit.json";

test("the finite Flow source allowance belongs only to its library unit",async()=>{
 const root=process.cwd(),policy=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8")).storage.sourceBoundary,manifest=Bun.TOML.parse(readFileSync(join(root,fixture.manifest),"utf8")) as any;
 const {effectiveCargoSourceBoundaryV1}=await import(join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts")),db=new Database(":memory:");
 try {for(const row of fixture.cases){const unit={manifest:fixture.manifest,packageName:fixture.packageName,target:fixture.target,kind:row.kind},actual=effectiveCargoSourceBoundaryV1(policy,manifest.package.metadata.semio["rust-source-boundary"],unit);const expected=db.query("SELECT CASE WHEN ?1 = ?2 THEN 270336 ELSE 262144 END AS bytes").get(row.kind,"library") as {bytes:number};expect(actual.maxSourceBytes).toBe(row.bytes);expect(actual.maxSourceBytes).toBe(expected.bytes);expect(actual.maxSourceFiles).toBe(32);expect(actual.maxActiveLines).toBe(4000);}}finally{db.close();}
});
