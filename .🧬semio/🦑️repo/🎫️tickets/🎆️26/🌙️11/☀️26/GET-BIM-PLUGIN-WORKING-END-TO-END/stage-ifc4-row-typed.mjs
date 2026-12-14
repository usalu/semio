import {readFile,writeFile,mkdir} from "node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-ifc4-row-typed-argument-delta",old="21574a7ab0fae9210911e7e76c945c27760949cc54672991cd8e73cea6b3a174",live="99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"hosted-stdio-ifc4-row-text-arguments-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");let a=s.indexOf("pub struct IssuedIfc4EntityLink");let b=s.indexOf("/// 🧵️ The mounted model export.",a);if(a<0||b<0)throw Error("anchor");let head=s.slice(0,a),body=s.slice(a,b),tail=s.slice(b);function rep(a,b){if(body.split(a).length!==2)throw Error("replacement "+a);body=body.replace(a,b)}
rep("aggregate: Option<Ifc4AggregateReceiver>, entity: Option<Ifc4EntityReceiver>,","aggregate: Option<Ifc4AggregateReceiver>, entity: Option<Ifc4EntityReceiver>, typed: Option<Ifc4TypedReceiver>, typed_children: Option<Ifc4AggregateReceiver>, typed_extent: usize, typed_index: usize,");
rep("aggregate: None, entity: None, payload:","aggregate: None, entity: None, typed: None, typed_children: None, typed_extent: 0, typed_index: 0, payload:");
rep("if self.text.is_none() { self.phase = 9; }","if self.text.is_none() { self.phase = if self.text_kind == 4 { 21 } else { 9 }; }");
rep("        if !cx.charge_work_unit() { return Ok(None); }\n        match self.phase {",`        if self.phase == 34 {
            if self.typed.is_some() { Ifc4TypedReceiver::close_slot(&mut self.typed, cx)?; }
            else if self.typed_children.is_some() { Ifc4AggregateReceiver::close_slot(&mut self.typed_children, cx)?; }
            else { self.phase = 9; }
            return Ok(None);
        }
        if !cx.charge_work_unit() { return Ok(None); }
        match self.phase {`);
rep("self.text_kind = match value { Part21Value::Str(_) => 1, Part21Value::Enum(_) => 2, Part21Value::Binary(_) => 3, _ => 0 };",`self.text_kind = match value {
                    Part21Value::Str(_) => 1, Part21Value::Enum(_) => 2, Part21Value::Binary(_) => 3,
                    Part21Value::Typed { items, .. } => {
                        if items.is_empty() || items.len() > 1024 { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "IFC4 typed child count requires another lane").into()); }
                        self.typed_extent = items.len(); self.typed_index = 0; 4
                    }
                    _ => 0
                };`);
rep("(1, Part21Value::Str(value)) | (2, Part21Value::Enum(value)) | (3, Part21Value::Binary(value)) => value.as_str(),","(1, Part21Value::Str(value)) | (2, Part21Value::Enum(value)) | (3, Part21Value::Binary(value)) | (4, Part21Value::Typed { name: value, .. }) => value.as_str(),");
rep(`                        if payload.1.is_some() { return Err(ValueError::invariant("IFC4 entity text already retained").into()); }
                        payload.1 = Some(match self.text_kind { 1 => IfcValue::String(value), 2 => IfcValue::Enum(value), 3 => IfcValue::Binary(value), _ => unreachable!() }); self.phase = 19;`,`                        if self.text_kind == 4 {
                            if payload.0.is_some() { return Err(ValueError::invariant("IFC4 typed name already retained").into()); }
                            payload.0 = Some(value);
                        } else {
                            if payload.1.is_some() { return Err(ValueError::invariant("IFC4 entity text already retained").into()); }
                            payload.1 = Some(match self.text_kind { 1 => IfcValue::String(value), 2 => IfcValue::Enum(value), 3 => IfcValue::Binary(value), _ => unreachable!() });
                        }
                        self.phase = 19;`);
rep('            _ => return Err(ValueError::invariant("IFC4 entity link already transferred").into()),',`            21 => { self.typed = Ifc4TypedReceiver::new(cx)?; if self.typed.is_some() { self.phase = 22; } }
            22 => {
                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                if self.typed.as_mut().expect("IFC4 typed owner").receive_name(&mut payload.0, cx)? { self.phase = 23; }
            }
            23 => { self.typed_children = Ifc4AggregateReceiver::new(self.typed_extent, cx)?; if self.typed_children.is_some() { self.phase = 24; } }
            24 => { if self.typed_children.as_mut().expect("IFC4 typed children").reserve(cx)? { self.phase = 25; } }
            25 => {
                if self.typed_index == self.typed_extent { self.phase = 30; }
                else if self.path.as_mut().expect("IFC4 entity path").descend(graph, read, self.typed_index, cx)? { self.phase = 26; }
            }
            26 => {
                let Some(value) = self.path.as_ref().expect("IFC4 entity path").loan(graph, read, cx)? else { return Ok(None); };
                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                if receive_part21_fixed_leaf(value, &mut payload.1, cx)? { self.phase = 27; }
            }
            27 => { if self.path.as_mut().expect("IFC4 entity path").ascend(graph, read, cx)? { self.phase = 28; } }
            28 => {
                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                if self.typed_children.as_mut().expect("IFC4 typed children").push(&mut payload.1, cx)? { self.phase = 29; }
            }
            29 => { self.typed_index += 1; self.phase = 25; }
            30 => {
                if let Some(value) = self.typed_children.as_mut().expect("IFC4 typed children").take(cx)? {
                    let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                    if payload.2.is_some() { return Err(ValueError::invariant("IFC4 typed children already retained").into()); }
                    payload.2 = Some(value); self.phase = 31;
                }
            }
            31 => {
                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                if self.typed.as_mut().expect("IFC4 typed owner").receive_children(&mut payload.2, cx)? { self.phase = 32; }
            }
            32 => {
                if let Some(value) = self.typed.as_mut().expect("IFC4 typed owner").take(cx)? {
                    let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                    if payload.1.is_some() { return Err(ValueError::invariant("IFC4 typed result already retained").into()); }
                    payload.1 = Some(value); self.phase = 34;
                }
            }
            _ => return Err(ValueError::invariant("IFC4 entity link already transferred").into()),`);
rep("        if let Some(owner) = self.text.as_ref() { return owner.close_demand(bytes); }","        if let Some(owner) = self.typed.as_ref() { return owner.close_demand(bytes); }\n        if let Some(owner) = self.typed_children.as_ref() { return owner.close_demand(bytes); }\n        if let Some(owner) = self.text.as_ref() { return owner.close_demand(bytes); }");
rep("        if owner.text.is_some() {",`        if owner.typed.is_some() {
            let step = Ifc4TypedReceiver::close_slot(&mut owner.typed, cx)?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if owner.typed_children.is_some() {
            let step = Ifc4AggregateReceiver::close_slot(&mut owner.typed_children, cx)?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if owner.text.is_some() {`);
s=head+body+tail;let next=h(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
