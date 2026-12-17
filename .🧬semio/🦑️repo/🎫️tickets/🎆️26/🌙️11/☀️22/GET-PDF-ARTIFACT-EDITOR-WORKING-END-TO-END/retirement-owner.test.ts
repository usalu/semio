import {expect,test} from "bun:test";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./retirement-owner.json" with {type:"json"};

test("the retirement loan belongs to the decoding crate",()=>{
 const root=process.cwd(),read=(path:string)=>readFileSync(join(root,path),"utf8"),toml=(path:string)=>Bun.TOML.parse(read(path)) as any;
 const decoding=toml(`${fixture.decoding}/📦️packages/🦀️rust/Cargo.toml`),consumer=toml(fixture.consumer),workspace=toml(fixture.workspace);
 expect(read(`${fixture.decoding}/🦀️.rs`)).toContain('#[path="♻️retirement/🦀️.rs"]mod retirement_loan;');
 expect(read(`${fixture.decoding}/🦀️.rs`)).toContain('pub use retirement_loan::{NativeRetirementDecodeControl,NativeDecodeCloseControl,NativePreparedDecodeControl}');
 expect(decoding.test.some((entry:any)=>entry.name==="native-continuation")).toBe(true);
 expect(consumer.dependencies[fixture.package]).toBeUndefined();
 expect(workspace.workspace.members).not.toContain(fixture.member);
 expect(existsSync(join(root,fixture.decoding,"♻️retirement/📦️packages/🦀️rust/Cargo.toml"))).toBe(false);
});
