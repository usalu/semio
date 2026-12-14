import {readFile,writeFile,mkdir} from "node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-ifc4-row-text-arguments-delta",old="ce70b58eb15eb69b49d75bfb5c4555fd8e0a0fb4da1c7330165b3a74e93c3a64",live="99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"hosted-stdio-ifc4-entity-link-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");let a=s.indexOf("pub struct IssuedIfc4EntityLink");let b=s.indexOf("/// 🧵️ The mounted model export.",a);if(a<0||b<0)throw Error("anchor");let head=s.slice(0,a),body=s.slice(a,b),tail=s.slice(b);function rep(a,b){if(body.split(a).length!==2)throw Error("replacement "+a);body=body.replace(a,b)}
rep("name: Option<IssuedIfc4TextLink>, path: Option<IssuedIfc4ValuePath>,","name: Option<IssuedIfc4TextLink>, path: Option<IssuedIfc4ValuePath>, text: Option<Ifc4OwnedTextReceiver>, text_kind: u8,");
rep("phase: 0, name: None, path: None, aggregate: None","phase: 0, name: None, path: None, text: None, text_kind: 0, aggregate: None");
rep("        if !cx.charge_work_unit() { return Ok(None); }\n        match self.phase {",`        if self.phase == 19 {
            Ifc4OwnedTextReceiver::close_slot(&mut self.text, cx)?;
            if self.text.is_none() { self.phase = 9; }
            return Ok(None);
        }
        if !cx.charge_work_unit() { return Ok(None); }
        match self.phase {`);
rep(`                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                if receive_part21_fixed_leaf(value, &mut payload.1, cx)? { self.phase = 9; }`,`                self.text_kind = match value { Part21Value::Str(_) => 1, Part21Value::Enum(_) => 2, Part21Value::Binary(_) => 3, _ => 0 };
                if self.text_kind != 0 { self.phase = 16; }
                else {
                    let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                    if receive_part21_fixed_leaf(value, &mut payload.1, cx)? { self.phase = 9; }
                }`);
rep(`            _ => return Err(ValueError::invariant("IFC4 entity link already transferred").into()),`,`            20 => { if cx.charge_retained_item(std::mem::size_of::<Option<IfcValue>>(), 0, 0)? { self.phase = 18; } }
            16 | 17 | 18 => {
                let Some(value) = self.path.as_ref().expect("IFC4 entity path").loan(graph, read, cx)? else { return Ok(None); };
                let text = match (self.text_kind, value) {
                    (1, Part21Value::Str(value)) | (2, Part21Value::Enum(value)) | (3, Part21Value::Binary(value)) => value.as_str(),
                    _ => return Err(ValueError::invariant("IFC4 entity text source changed").into()),
                };
                match self.phase {
                    16 => { self.text = Ifc4OwnedTextReceiver::new(text, cx)?; if self.text.is_some() { self.phase = 17; } }
                    17 => { if self.text.as_mut().expect("IFC4 text receiver").step(text, cx)? { self.phase = 20; } }
                    _ => if let Some(value) = self.text.as_mut().expect("IFC4 text receiver").take(text, cx)? {
                        let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                        if payload.1.is_some() { return Err(ValueError::invariant("IFC4 entity text already retained").into()); }
                        payload.1 = Some(match self.text_kind { 1 => IfcValue::String(value), 2 => IfcValue::Enum(value), 3 => IfcValue::Binary(value), _ => unreachable!() }); self.phase = 19;
                    }
                }
            }
            _ => return Err(ValueError::invariant("IFC4 entity link already transferred").into()),`);
rep("        if let Some(owner) = self.entity.as_ref() { return owner.close_demand(bytes); }","        if let Some(owner) = self.text.as_ref() { return owner.close_demand(bytes); }\n        if let Some(owner) = self.entity.as_ref() { return owner.close_demand(bytes); }");
rep("        if owner.entity.is_some() {",`        if owner.text.is_some() {
            let step = Ifc4OwnedTextReceiver::close_slot(&mut owner.text, cx)?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if owner.entity.is_some() {`);
s=head+body+tail;let next=h(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
