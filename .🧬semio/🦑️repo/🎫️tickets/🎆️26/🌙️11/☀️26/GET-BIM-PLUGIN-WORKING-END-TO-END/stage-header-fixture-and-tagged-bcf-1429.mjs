import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const g=import.meta.dir+"/🗑️generated";
const h=b=>createHash("sha256").update(b).digest("hex");
async function exact(p,d){const s=await Bun.file(g+"/"+p).text();if(h(s)!==d)throw Error("unbound source "+p);return s;}
function replace(s,a,b){if(s.split(a).length!==2)throw Error("changed splice "+a);return s.replace(a,()=>b);}
const prior="house-ifc2x3-usage-successor-after-opening-authority-1422-delta";
const [[p,live,,previous]]=JSON.parse(await exact(prior+"/updates.json","2a23cdb718ca7d378f51152999ece72573e51bd8f0bbc08becfe7d6e6ae830c7"));
let s=await exact(prior+"/objects/"+previous,previous);
const kind="impl OriginalBcfProductLookup {";
s=replace(s,kind,"fn tagged_bcf_occurrence(instance: &Part21Instance) -> Option<(&str, &str)> {\n    let [(name, args)] = instance.entities.as_slice() else { return None; };\n    if !matches!(\n        name.as_str(),\n        \"IFCAIRTERMINAL\" | \"IFCBEAM\" | \"IFCBEAMSTANDARDCASE\" | \"IFCBUILDINGELEMENTPROXY\"\n            | \"IFCCABLECARRIERFITTING\" | \"IFCCABLECARRIERSEGMENT\" | \"IFCCOLUMN\" | \"IFCCOLUMNSTANDARDCASE\"\n            | \"IFCCOVERING\" | \"IFCCURTAINWALL\" | \"IFCDOOR\" | \"IFCDOORSTANDARDCASE\" | \"IFCDUCTFITTING\"\n            | \"IFCDUCTSEGMENT\" | \"IFCFURNITURE\" | \"IFCLIGHTFIXTURE\" | \"IFCMEMBER\" | \"IFCMEMBERSTANDARDCASE\"\n            | \"IFCOPENINGELEMENT\" | \"IFCPIPEFITTING\" | \"IFCPIPESEGMENT\" | \"IFCPLATE\" | \"IFCPLATESTANDARDCASE\"\n            | \"IFCRAILING\" | \"IFCRAMP\" | \"IFCRAMPFLIGHT\" | \"IFCROOF\" | \"IFCSANITARYTERMINAL\" | \"IFCSLAB\"\n            | \"IFCSLABSTANDARDCASE\" | \"IFCSTAIR\" | \"IFCSTAIRFLIGHT\" | \"IFCWALL\" | \"IFCWALLSTANDARDCASE\"\n            | \"IFCWINDOW\" | \"IFCWINDOWSTANDARDCASE\"\n    ) {\n        return None;\n    }\n    args.get(7)?.as_str().zip(args.first()?.as_str())\n}\n\n#[cfg(test)]\nmod original_bcf_tag_tests {\n    use super::{Part21Instance, Part21Value, tagged_bcf_occurrence};\n\n    #[test]\n    fn resolves_office_beam_from_its_emitted_tag_and_global_id() {\n        let mut args = vec![Part21Value::Unset; 8];\n        args[0] = Part21Value::Str(\"2f1e9_XyC9RpueGcMHlcu2\".into());\n        args[7] = Part21Value::Str(\"bm-0-x-A1\".into());\n        let mut row = Part21Instance { id: 1, entities: vec![(\"IFCBEAM\".into(), args)] };\n        assert_eq!(tagged_bcf_occurrence(&row), Some((\"bm-0-x-A1\", \"2f1e9_XyC9RpueGcMHlcu2\")));\n        row.entities[0].0 = \"IFCPROJECT\".into();\n        assert_eq!(tagged_bcf_occurrence(&row), None);\n    }\n}\n\n"+kind);
s=replace(s,'let instance = &doc.instances[self.row]; let candidate = if instance.entities.len() == 1 { let (name, args) = &instance.entities[0]; if name == "IFCWALL" || name == "IFCWALLSTANDARDCASE" || name == "IFCSTAIR" { args.get(7).and_then(|value| value.as_str()).zip(args.get(0).and_then(|value| value.as_str())) } else { None } } else { None };','let candidate = tagged_bcf_occurrence(&doc.instances[self.row]);');
s=replace(s,'if self.row == doc.instances.len() { if self.matched.is_none() { return Err(ValueError::invariant("IFC export omitted selected wall or stair").into()); } if !cx.charge_work_unit() { return Ok(false); } self.done = true; return Ok(true); }',`if self.row == doc.instances.len() {
            if self.matched.is_none() { return Err(ValueError::invariant("IFC export omitted selected product").into()); }
            if !cx.charge_work_unit() || !cx.charge_retained_item(size_of::<bool>(),0,0)? { return Ok(false); }
            self.done = true;
            return Ok(true);
        }`);
s=replace(s,`        if !cx.charge_work_unit() { return Ok(false); }
        if advance_byte { self.byte = next_byte; } else { if found { self.matched = Some(self.row); } self.row = next_row; self.byte = 0; } Ok(false)`,`        let copy = size_of::<usize>() + if advance_byte { 0 } else { size_of::<usize>() }
            + if found { size_of::<Option<usize>>() } else { 0 };
        if !cx.charge_work_units(if found { 23 } else { 1 }) || !cx.charge_retained_item(copy,0,0)? { return Ok(false); }
        if advance_byte { self.byte = next_byte; } else { if found { self.matched = Some(self.row); } self.row = next_row; self.byte = 0; }
        Ok(false)`);
s=replace(s,"pub use original_header::{OriginalIfcHeaderText,OriginalIfcHeaderField};","pub use original_header::{OriginalIfcHeader,OriginalIfcHeaderText,OriginalIfcHeaderField};");
const fixture=await exact("house-original-part21-header-assembly-fixture-snippet.rs","1438d6cc20d3b73e4f6a5d165f95a20434dec2e638d62e2b0d5620803278e1f6");
const zone="retire_sweep_states!(zone_receipts);";
s=replace(s,zone,fixture+"\n"+zone);
const hash=h(s),stage="house-paid-header-fixture-and-tagged-bcf-1429-delta",o=g+"/"+stage;
mkdirSync(o+"/objects",{recursive:true});
writeFileSync(o+"/objects/"+hash,s,{flag:"wx"});
const manifest=JSON.stringify([[p,live,previous,hash]]);
writeFileSync(o+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(manifest),hash}));