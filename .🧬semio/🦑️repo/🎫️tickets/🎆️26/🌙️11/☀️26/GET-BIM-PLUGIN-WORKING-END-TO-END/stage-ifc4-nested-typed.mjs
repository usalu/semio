import {readFile,writeFile,mkdir} from "node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-stdio-nested-typed-argument-delta",old="a1d6b99a9fb895328a82a08968264feee358e88168076cd4c86182ab5b10864f",live="99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-stdio-issued-document-entity-list-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");
let d=await readFile(join(g,"ifc4-issued-argument-link.rs"),"utf8");d=d.slice(d.indexOf("\n")+1);if(s.split(d).length!==2)throw Error("donor mismatch");let body=d;function rep(a,b){if(body.split(a).length!==2)throw Error("replacement "+a);body=body.replace(a,b)}
rep("struct IssuedIfc4ArgumentFrame { extent: usize, index: usize, owner: Option<Ifc4AggregateReceiver> }","struct IssuedIfc4ArgumentFrame { extent: usize, index: usize, owner: Option<Ifc4AggregateReceiver>, typed: Option<Ifc4TypedReceiver>, is_typed: bool }");
rep("frames: [Option<IssuedIfc4ArgumentFrame>; 16], depth: usize,","frames: [Option<IssuedIfc4ArgumentFrame>; 17], depth: usize,");
rep("phase: u8, text_kind: u8, payload: ControlledRetirement<Option<IfcValue>>,","phase: u8, text_kind: u8, payload: ControlledRetirement<Option<IfcValue>>, name: ControlledRetirement<Option<String>>,");
rep("payload: ControlledRetirement::retain(None) }))","payload: ControlledRetirement::retain(None), name: ControlledRetirement::retain(None) }))");
rep("if self.text.is_none() { self.phase = 8; }","if self.text.is_none() { self.phase = if self.text_kind == 4 { 16 } else { 8 }; }");
rep(`            Ifc4AggregateReceiver::close_slot(&mut frame.owner, cx)?;
            if frame.owner.is_none() {`,`            if frame.typed.is_some() {
                Ifc4TypedReceiver::close_slot(&mut frame.typed, cx)?;
                return Ok(None);
            }
            if frame.owner.is_some() {
                Ifc4AggregateReceiver::close_slot(&mut frame.owner, cx)?;
                return Ok(None);
            }
            if frame.owner.is_none() {`);
rep("IssuedIfc4ArgumentFrame { extent: items.len(), index: 0, owner: None }","IssuedIfc4ArgumentFrame { extent: items.len(), index: 0, owner: None, typed: None, is_typed: false }");
rep(`                    Part21Value::Str(_) | Part21Value::Enum(_) | Part21Value::Binary(_) => {`,`                    Part21Value::Typed { items, .. } => {
                        if self.depth == self.frames.len() || items.len() > 1024 { return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "IFC4 typed wrapper exceeds bounded scope").into()); }
                        if !cx.charge_retained_item(std::mem::size_of::<Option<IssuedIfc4ArgumentFrame>>(), 0, 0)? { return Ok(None); }
                        self.frames[self.depth] = Some(IssuedIfc4ArgumentFrame { extent: items.len(), index: 0, owner: None, typed: None, is_typed: true });
                        self.depth += 1; self.text_kind = 4; self.phase = 2;
                    }
                    Part21Value::Str(_) | Part21Value::Enum(_) | Part21Value::Binary(_) => {`);
rep("(1, Part21Value::Str(value)) | (2, Part21Value::Enum(value)) | (3, Part21Value::Binary(value)) => value.as_str(),","(1, Part21Value::Str(value)) | (2, Part21Value::Enum(value)) | (3, Part21Value::Binary(value)) | (4, Part21Value::Typed { name: value, .. }) => value.as_str(),");
rep(`                        let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 argument retiring"))?;
                        if payload.is_some() { return Err(ValueError::invariant("IFC4 argument already retained").into()); }
                        *payload = Some(match self.text_kind { 1 => IfcValue::String(value), 2 => IfcValue::Enum(value), 3 => IfcValue::Binary(value), _ => unreachable!() }); self.phase = 7;`,`                        if self.text_kind == 4 {
                            let name = self.name.original_mut().ok_or_else(|| ValueError::invariant("IFC4 typed name retiring"))?;
                            if name.is_some() { return Err(ValueError::invariant("IFC4 typed name already retained").into()); }
                            *name = Some(value);
                        } else {
                            let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 argument retiring"))?;
                            if payload.is_some() { return Err(ValueError::invariant("IFC4 argument already retained").into()); }
                            *payload = Some(match self.text_kind { 1 => IfcValue::String(value), 2 => IfcValue::Enum(value), 3 => IfcValue::Binary(value), _ => unreachable!() });
                        }
                        self.phase = 7;`);
rep("*payload = Some(value); self.phase = 13;","*payload = Some(value); self.phase = if frame.is_typed { 19 } else { 13 };");
rep('            _ => return Err(ValueError::invariant("IFC4 argument already transferred").into()),',`            16 => {
                let frame = self.frames[self.depth - 1].as_mut().expect("IFC4 typed frame");
                frame.typed = Ifc4TypedReceiver::new(cx)?; if frame.typed.is_some() { self.phase = 17; }
            }
            17 => {
                let frame = self.frames[self.depth - 1].as_mut().expect("IFC4 typed frame");
                let name = self.name.original_mut().ok_or_else(|| ValueError::invariant("IFC4 typed name retiring"))?;
                if frame.typed.as_mut().expect("IFC4 typed receiver").receive_name(name, cx)? {
                    self.phase = if frame.extent == 0 { 18 } else { 9 };
                }
            }
            18 => {
                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 argument retiring"))?;
                if payload.is_some() { return Err(ValueError::invariant("IFC4 typed children already retained").into()); }
                if cx.charge_retained_item(std::mem::size_of::<Option<IfcValue>>(), 0, 0)? {
                    *payload = Some(IfcValue::Aggregate(Vec::new())); self.phase = 19;
                }
            }
            19 => {
                let frame = self.frames[self.depth - 1].as_mut().expect("IFC4 typed frame");
                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 argument retiring"))?;
                if frame.typed.as_mut().expect("IFC4 typed receiver").receive_children(payload, cx)? { self.phase = 20; }
            }
            20 => {
                let frame = self.frames[self.depth - 1].as_mut().expect("IFC4 typed frame");
                if let Some(value) = frame.typed.as_mut().expect("IFC4 typed receiver").take(cx)? {
                    let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 argument retiring"))?;
                    if payload.is_some() { return Err(ValueError::invariant("IFC4 typed result already retained").into()); }
                    *payload = Some(value); self.phase = 13;
                }
            }
            _ => return Err(ValueError::invariant("IFC4 argument already transferred").into()),`);
rep("        if !self.payload.terminal_is_empty() { return self.payload.selected_demand(bytes); }","        if !self.payload.terminal_is_empty() { return self.payload.selected_demand(bytes); }\n        if !self.name.terminal_is_empty() { return self.name.selected_demand(bytes); }");
rep("            if let Some(owner) = frame.owner.as_ref() { return owner.close_demand(bytes); }","            if let Some(owner) = frame.typed.as_ref() { return owner.close_demand(bytes); }\n            if let Some(owner) = frame.owner.as_ref() { return owner.close_demand(bytes); }");
rep("        if owner.text.is_some() {",`        if !owner.name.terminal_is_empty() {
            let bytes = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.name.selected_demand(bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.name.step(bytes, effect))?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if owner.text.is_some() {`);
rep("            if frame.owner.is_some() {\n                let step = Ifc4AggregateReceiver::close_slot(&mut frame.owner, cx)?;",`            if frame.typed.is_some() {
                let step = Ifc4TypedReceiver::close_slot(&mut frame.typed, cx)?;
                return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
            }
            if frame.owner.is_some() {
                let step = Ifc4AggregateReceiver::close_slot(&mut frame.owner, cx)?;`);
s=s.replace(d,body);
let a=s.indexOf("pub struct IssuedIfc4EntityLink");let b=s.indexOf("/// 🧱️ One unfinished aggregate",a);let entity=s.slice(a,b);
let before=`                if let Part21Value::List(items) = value {
                    if !items.is_empty() { self.phase = 35; return Ok(None); }
                }`;
let after=`                if matches!(value, Part21Value::Typed { .. }) || matches!(value, Part21Value::List(items) if !items.is_empty()) {
                    self.phase = 35; return Ok(None);
                }`;
if(entity.split(before).length!==2)throw Error("entity dispatch anchor");entity=entity.replace(before,after);s=s.slice(0,a)+entity+s.slice(b);
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
