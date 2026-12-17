import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {dirname,resolve} from "node:path";
import fixture from "./package-fixture.json" with {type:"json"};

test("drawing SVG export has a real Cargo owner for its source imports",()=>{
 const dir=fileURLToPath(new URL("../../../..",import.meta.url)),manifest=resolve(dir,"📦️packages/🦀️rust/Cargo.toml"),packageData=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any,source=readFileSync(resolve(dir,"🔖️1.1/✳️any/🦀️.rs"),"utf8");using db=new Database(":memory:");expect(packageData.package.name).toBe(fixture.package);expect(resolve(dirname(manifest),packageData.lib.path)).toBe(resolve(dir,"🔖️1.1/✳️any/🦀️.rs"));for(const dep of fixture.dependencies)expect((db.query("select exists(select 1 from json_each(?1) where value=?2) as found").get(JSON.stringify(Object.keys(packageData.dependencies)),dep) as {found:number}).found).toBe(1);expect(source).toContain("extern crate semio_os_kernel as store;");
});
