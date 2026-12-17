import {expect,test} from "bun:test";
test("repo cargo metadata under test-file",()=>{
 const done=Bun.spawnSync(["repo","cargo","--store=shared","--configuration=prototype","--","metadata","--no-deps","--format-version=1","--manifest-path",`${process.cwd()}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml`],{env:process.env});
 console.log("OUT",done.exitCode,new TextDecoder().decode(done.stderr).slice(0,400));
 expect(done.exitCode).toBe(0);
});
