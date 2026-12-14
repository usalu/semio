import assert from "node:assert/strict";
import { mkdirSync as mkdir, readFileSync as read, writeFileSync as write } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-build-2259");
const hash=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const inventory=read(join(stage,"inventory.json"));
assert.equal(hash(inventory),"6f6c3d77d989ec4062bfd56d5f16e6ce90e7f9e7455ba5d090af641a8863969c");
const [path,live,pre]=JSON.parse(inventory).find(([p])=>p.endsWith("🏗️ifc/🧰️writer/🦀️.rs"));
const wallDir=join(g,"bim-paid-wall-boolean-pair-2259-delta"),wallManifest=read(join(wallDir,"updates.json"));
assert.equal(hash(wallManifest),"ce037caf7f198f886af3a649de6ddf4f6bf19bcf9bc086e36c596f12cf87c459");
const [[wallPath,wallLive,wallPre,wallPost]]=JSON.parse(wallManifest);
assert.deepEqual([wallPath,wallLive,wallPre],[path,live,pre]);
assert.equal(hash(read(join(stage,"objects",pre))),pre);
let source=read(join(wallDir,"objects",wallPost),"utf8");assert.equal(hash(source),wallPost);
function change(from,to,count=1){
 assert.equal(source.split(from).length-1,count,from);
 source=source.replaceAll(from,to);
}
change("/// 🏡 Lends the roof property's retained cursor for its next source-bound stage.\nfn roof_property_cursor_source<'a>(", "/// 📎 Lends one retained cursor to the next source-bound stage.\nfn paid_cursor_source<'a, T>(");
change("    page: &'a semio_framework_value::PagedList<OriginalIfcPropertyCursor, 1>,","    page: &'a semio_framework_value::PagedList<T, 1>,");
change(") -> Result<Option<&'a OriginalIfcPropertyCursor>, semio_os_kernel::InferenceWorkFailure> {",") -> Result<Option<&'a T>, semio_os_kernel::InferenceWorkFailure> {");
change("issued IFC roof property cursor missing","issued IFC paid cursor missing");
change("issued IFC roof property cursor loan denied","issued IFC paid cursor loan denied");
change("roof_property_cursor_source(", "paid_cursor_source(",4);
const fields=[
 ["tail_set",3,"new","set",4,27],
 ["roof_set",4,"new","roof set",2,31],
 ["space_set",5,"new","space set",2,null],
 ["wall_set",6,"four","wall set",2,null],
 ["window_set",7,"new","window set",0,null],
];
const page="semio_framework_value::PagedList<OriginalIfcSetCursor, 1>";
for(const [field,index,ctor,label,reads,id] of fields){
 change("    "+field+": Option<OriginalIfcSetCursor>,","    "+field+": Option<"+page+">,");
 change("    "+field+"_retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<OriginalIfcSetCursor>>,",
   "    "+field+"_retirement: Option<semio_framework_value::retirement::controlled::ControlledRetirement<"+page+">>,");
 const value="OriginalIfcSetCursor::"+ctor+"("+index+", ids, shape)";
 const work=field==="wall_set"?"":"            if !cx.charge_work_unit() { return Ok(false); }\n";
 change(`        if self.${field}.is_none() {
${work}            if !cx.charge_retained_item(std::mem::size_of::<Option<OriginalIfcSetCursor>>(), 0, 0)? { return Ok(false); }
            self.${field} = Some(${value}); return Ok(false);
        }
        let cursor = self.${field}.as_mut().expect("issued IFC ${label} cursor");`,
 `        let Some(cursor) = paid_donor_slot_step(&mut self.${field}, || ${value}, cx)? else { return Ok(false); };`);
 const prefix="        let preceding = self."+field+'.as_ref().and_then(|cursor| cursor.id).ok_or_else(|| ValueError::invariant("';
 const readers=source.split("\n").filter(line=>line.startsWith(prefix));
 assert.equal(readers.length,reads,field);
 for(const line of new Set(readers)){
  const error=line.slice(prefix.length,line.lastIndexOf('"'));
  const replacement=[
   '        let page = self.'+field+'.as_ref().ok_or_else(|| ValueError::invariant("'+error+'"))?;',
   '        let Some(set) = paid_cursor_source(page, cx)? else { return Ok(false); };',
   '        let preceding = set.id.ok_or_else(|| ValueError::invariant("'+error+'"))?;'
  ].join("\n");
  change(line,replacement,readers.filter(reader=>reader===line).length);
 }
 const from=`owner.as_ref().unwrap().${field}.as_ref().unwrap().id`;
 const found=source.split(from).length-1;
 if(id!==null)assert.equal(found,1);
 if(found)change(from,`owner.as_ref().unwrap().${field}.as_ref().unwrap().get(0).unwrap().id`,found);
 assert.ok(source.includes("selected_original_ifc_pair(&self."+field+", &self."+field+"_retirement, bytes)"));
 assert.ok(source.includes("step_original_ifc_pair(&mut owner."+field+", &mut owner."+field+"_retirement, action, demand, bytes, cx)"));
}
const ids=fields.map(([field])=>"self."+field+".as_ref().and_then(|cursor| cursor.id)").join(", ");
change(`        let ids = [self.property_set_id, self.next_set_id, self.door_set_id, ${ids}];`,
`        let mut ids = [self.property_set_id, self.next_set_id, self.door_set_id, None, None, None, None, None];
        for (id, slot) in ids[3..].iter_mut().zip([&self.tail_set, &self.roof_set, &self.space_set, &self.wall_set, &self.window_set]) {
            let page = slot.as_ref().ok_or_else(|| ValueError::invariant("issued IFC template owners incomplete"))?;
            let Some(set) = paid_cursor_source(page, cx)? else { return Ok(false); };
            *id = set.id;
        }`);
change('            let template=self.wall_set.as_ref().filter(|set|set.template_index==6 && set.shape==IfcPropertySetShape::Wall).and_then(|set|set.id).ok_or_else(||ValueError::invariant("issued IFC wall extra template missing"))?;',
`            let page = self.wall_set.as_ref().ok_or_else(|| ValueError::invariant("issued IFC wall extra template missing"))?;
            let Some(set) = paid_cursor_source(page, cx)? else { return Ok(false); };
            if set.template_index != 6 || set.shape != IfcPropertySetShape::Wall { return Err(ValueError::invariant("issued IFC wall extra template missing").into()); }
            let template = set.id.ok_or_else(|| ValueError::invariant("issued IFC wall extra template missing"))?;`);
const post=hash(source),out=join(g,"bim-paid-template-sets-and-wall-boolean-2302-delta");
const rustfmt=Bun.spawnSync(["rustup","which","rustfmt"]).stdout.toString().trim();
const parsed=Bun.spawnSync([rustfmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"inherit"});
assert.equal(parsed.exitCode,0);
mkdir(join(out,"objects"),{recursive:true});write(join(out,"objects",post),source);
const delta=JSON.stringify([[path,live,pre,post]]);
write(join(out,"updates.json"),delta);console.log(JSON.stringify({manifest:hash(delta),post,pre}));
