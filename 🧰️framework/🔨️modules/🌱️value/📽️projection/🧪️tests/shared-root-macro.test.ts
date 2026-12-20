import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";

test("one shared-root projection macro retains the funded clone and owned projection",()=>{
 const root=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),shared=readFileSync(new URL("../🔗️shared-root/🦀️.rs",import.meta.url),"utf8"),count=(text:string)=>(text.match(/macro_rules!\s+shared_typed_root_projection\b/gu)??[]).length;
 using db=new Database(":memory:");const oracle=db.query("select ?1 + ?2 as count").get(count(root),count(shared)) as {count:number};expect(oracle.count).toBe(1);
 expect(root).toContain("SharedRootCursor<Self>");expect(root).toContain("OwnedFieldProjection<Self>");expect(shared).toContain("pub struct SharedRootProjection");
 expect(root).toContain(`#[macro_export]
macro_rules! shared_typed_root_projection {
 ($root:ty) => {
  impl $crate::retained_clone::RetainedClone for $root {
   type Cursor = $crate::retained_clone::SharedRootCursor<Self>;
   fn retained_clone_cursor() -> Self::Cursor { Default::default() }
  }
  unsafe impl $crate::SnapshotProjection for $root {
   type Output = Self;
   type Projection = $crate::snapshot_projection::OwnedFieldProjection<Self>;
   fn projection_birth_demand() -> $crate::RetirementDemand { $crate::snapshot_projection::OwnedFieldProjection::<Self>::birth_demand() }
   fn projection_birth_work_demand() -> Result<u64, $crate::ValueError> { Ok(1) }
   fn projection_seed() -> Self::Projection { $crate::snapshot_projection::OwnedFieldProjection::<Self>::new() }
  }
 };
}`);
});
