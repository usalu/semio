import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
const p="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/",e=p+"✏️editor/",stage=import.meta.dir+"/🗑️generated/s";
const hash=(x:string)=>createHash("sha256").update(x).digest("hex");
test("staged split preserves original helper bodies and exact wall test",async()=>{
 const manifest=await Bun.file(stage+"/stage.json").json();
 const read=async(path:string)=>{const digest=manifest.objects[path],s=await Bun.file(stage+"/objects/"+digest).text();expect(hash(s)).toBe(digest);return s;};
 const helper=await read(e+"retained-test-support.rs"),wall=await read(e+"blank-wall-roundtrip.rs"),tests=await read(e+"tests.rs"),behavior=await read(e+"🧪️behavior.rs"),focused=await read(e+"🧪️roundtrip.rs"),cargo=await read(p+"📦️packages/🦀️rust/Cargo.toml");
 const expected:Record<string,string>={loaned:"a350fc00ad806364a16c47aa2993d9f7fab78cc172340e3c5630a5845fcb35e4",reference_operation_wire:"2e3b9467e53ad49f74557254778bf696ab1944b9ffb111e777e235420a029866",retained_contiguous_owner_loan:"566653e44a4feccb80e1f84156aa243c8a4a02a2b5ba1ba98ad2d59e8eb739ae",retained_edit_control_case:"e80ff03f76c6e9212e752b794c393df39acb8b09ffaad259a370e43266166f8f",blank_details_retained_edits_preserve_wall_identity:"04c85e3fb6f54e1a4921e08407fa863de4dce3ef42eb55fec2e56f19c380c1a4"};
 expected.retained_contiguous_owner_loan="566653e44a4feccb80e1f84156aa243c8a4a02a2b5ba1ba98ad2d59e8eb739ae";
 for(const [name,digest] of Object.entries(expected)){
  const source=name.startsWith("blank_")?wall:helper,token="fn "+name+(name==="loaned"?"<T>(":"("),at=source.indexOf(token),end=source.indexOf("\n}\n",at);
  expect(at).toBeGreaterThan(-1);
  expect(hash(source.slice(at,end+3))).toBe(digest);
 }
 expect(tests).not.toContain("fn blank_details_retained_edits_preserve_wall_identity");
 for(const source of [behavior,focused])expect(source).toContain('mod blank_wall_roundtrip;');
 expect(focused).not.toContain('include!("🧪️support.rs")');
 expect(cargo).toContain('name = "editor-roundtrip"');
});
