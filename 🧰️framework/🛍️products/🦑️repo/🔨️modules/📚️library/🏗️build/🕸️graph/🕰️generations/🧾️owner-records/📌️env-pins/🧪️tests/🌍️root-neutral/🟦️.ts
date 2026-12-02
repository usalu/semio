import {expect,test} from "bun:test";
import {indexTextRewriterV1} from "../../../../🌐️remote-exchange/🧳️portable/🟦️.ts";
import {ownerFactDigestsV1} from "../../🟨️.mjs";

const index=(root:string)=>({owners:["a","b"],rows:[{kind:"digest",path:root+"/a/src/lib.rs",fact:{sha256:"1".repeat(64),size:3}},{kind:"digest",path:root+"/shared/Cargo.toml",fact:{sha256:"2".repeat(64),size:5}},{kind:"digest",path:root+"/b/src/main.rs",fact:{sha256:"3".repeat(64),size:7}}],classes:[{o:[0,1],r:[1]},{o:[0],r:[0]},{o:[1],r:[2]}]});

test("the facts digest of an owner is the same on checkouts with different roots once the path is neutral, differs without it, and still moves when a file moves",()=>{
 const names=["a","b"],neutral=(root:string)=>indexTextRewriterV1(root,"neutralize");
 const at=ownerFactDigestsV1(index("/work/a"),names,neutral("/work/a")),other=ownerFactDigestsV1(index("/other/b"),names,neutral("/other/b"));
 expect(other).toEqual(at);expect(at.a).not.toBe(at.b);
 expect(ownerFactDigestsV1(index("/work/a"),names)).not.toEqual(ownerFactDigestsV1(index("/other/b"),names));
 expect(ownerFactDigestsV1(index("/work/a"),names)).toEqual(ownerFactDigestsV1(index("/work/a"),names,text=>text));
 const moved=index("/other/b");moved.rows[0]!.fact.sha256="9".repeat(64);
 const changed=ownerFactDigestsV1(moved,names,neutral("/other/b"));expect(changed.a).not.toBe(at.a);expect(changed.b).toBe(at.b);
});
