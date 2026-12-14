import assert from "node:assert/strict";
import { mkdirSync as mkdir, readFileSync as read, writeFileSync as write } from "node:fs";
import { join } from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),stage=join(generated,"bim-build-2255");
const hash=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const inventory=read(join(stage,"inventory.json"));
assert.equal(hash(inventory),"d255feb3abefebfd93797a85e1a2b0518d23391fc80682e8a5b27eb2100b9460");
const [path,live,pre]=JSON.parse(inventory).find(([p])=>p.endsWith("🏗️ifc/🧰️writer/🦀️.rs"));
let source=read(join(stage,"objects",pre),"utf8");assert.equal(hash(source),pre);
function change(from,to,number=1){
 assert.equal(source.split(from).length-1,number,from);
 source=source.replaceAll(from,to);
}
const page="semio_framework_value::PagedList<OriginalIfcPropertyCursor, 1>";
for(const [field,index,previous,isSet,labels] of [
 ["roof_real",0,"preceding",true,"roof real"],["roof_enumerated",1,"enumeration_id",false,"roof enumerated"]
]){
 change("    "+field+": Option<OriginalIfcPropertyCursor>,","    "+field+": Option<"+page+">,");
 change("    "+field+"_retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<OriginalIfcPropertyCursor>>,",
   "    "+field+"_retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<"+page+">>,");
 const cursor="OriginalIfcPropertyCursor::new(4, "+index+", "+previous+", "+isSet+")";
 change(`        if self.${field}.is_none() {
            if !cx.charge_work_unit() { return Ok(false); }
            if !cx.charge_retained_item(std::mem::size_of::<Option<OriginalIfcPropertyCursor>>(), 0, 0)? { return Ok(false); }
            self.${field} = Some(${cursor}); return Ok(false);
        }
        let cursor = self.${field}.as_mut().expect("issued IFC ${labels} cursor");`,
 `        let Some(cursor) = paid_donor_slot_step(&mut self.${field}, || ${cursor}, cx)? else { return Ok(false); };`);
 change(`self.${field}.as_ref().ok_or_else(|| ValueError::invariant("issued IFC ${labels} cursor missing"))?;`,
 `self.${field}.as_ref().ok_or_else(|| ValueError::invariant("issued IFC ${labels} cursor missing"))?;
        let Some(${field==="roof_real"?"real":"enumerated"}) = roof_property_cursor_source(${field==="roof_real"?"real":"enumerated"}, cx)? else { return Ok(false); };`,
 field==="roof_real"?3:1);
 change(`owner.as_ref().unwrap().${field}.as_ref().unwrap().id`,`owner.as_ref().unwrap().${field}.as_ref().unwrap().get(0).unwrap().id`);
}
const anchor="    /// 🏠️ Emits the next supported authored real property after the completed energy set.";
assert.equal(source.split(anchor).length,2);
const helper=`/// 🏡 Lends the roof property's retained cursor for its next source-bound stage.
fn roof_property_cursor_source<'a>(
    page: &'a semio_framework_value::PagedList<OriginalIfcPropertyCursor, 1>,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<Option<&'a OriginalIfcPropertyCursor>, semio_os_kernel::InferenceWorkFailure> {
    use semio_framework_value::ValueError;
    if page.len() != 1 { return Err(ValueError::invariant("issued IFC roof property cursor missing").into()); }
    let quote = page.get_source_work_demand(0).map_err(ValueError::from)?;
    if !cx.charge_work_units(quote) { return Ok(None); }
    let cursor = page.get_source_step(0, quote).result.map_err(ValueError::from)?
        .ok_or_else(|| ValueError::invariant("issued IFC roof property cursor loan denied"))?;
    Ok(Some(cursor))
}

`;
const at="#[derive(semio_framework_value::RetireOwned)]\nstruct OriginalIfcSetCursor";
change(at,helper+at);
for(const field of ["roof_real","roof_enumerated"]){
 assert.ok(source.includes("selected_original_ifc_pair(&self."+field+", &self."+field+"_retirement, bytes)"));
 assert.ok(source.includes("step_original_ifc_pair(&mut owner."+field+", &mut owner."+field+"_retirement, action, demand, bytes, cx)"));
}
const post=hash(source),out=join(generated,"ifc2x3-paid-roof-property-cursors-2257-delta");
const parsed=Bun.spawnSync([Bun.spawnSync(["rustup","which","rustfmt"]).stdout.toString().trim(),"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"inherit"});
assert.equal(parsed.exitCode,0);
mkdir(join(out,"objects"),{recursive:true});write(join(out,"objects",post),source);
const delta=JSON.stringify([[path,live,pre,post]]);
write(join(out,"updates.json"),delta);console.log(JSON.stringify({manifest:hash(delta),post,pre}));
