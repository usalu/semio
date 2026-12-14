import {readFile,writeFile,mkdir} from "node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-stdio-issued-entity-list-argument-delta",old="73339f3a96c08c0839dafb3cdb08fe19682b3b665132b7e517fd452d41f9eb71",live="99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-stdio-issued-argument-link-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");let a=s.indexOf("pub struct IssuedIfc4EntityLink");let b=s.indexOf("/// 🧱️ One unfinished aggregate",a);if(a<0||b<0)throw Error("anchor");let head=s.slice(0,a),body=s.slice(a,b),tail=s.slice(b);function rep(a,b){if(body.split(a).length!==2)throw Error("replacement "+a);body=body.replace(a,b)}
rep("name: Option<IssuedIfc4TextLink>, path: Option<IssuedIfc4ValuePath>, text: Option<Ifc4OwnedTextReceiver>, text_kind: u8,","name: Option<IssuedIfc4TextLink>, path: Option<IssuedIfc4ValuePath>, text: Option<Ifc4OwnedTextReceiver>, text_kind: u8, argument: Option<IssuedIfc4ArgumentLink>,");
rep("phase: 0, name: None, path: None, text: None, text_kind: 0, aggregate: None","phase: 0, name: None, path: None, text: None, text_kind: 0, argument: None, aggregate: None");
rep("        if self.phase == 19 {",`        if self.phase == 36 {
            if let Some(value) = self.argument.as_mut().expect("IFC4 list argument").step(graph, read, cx)? {
                let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 entity payload retiring"))?;
                if payload.1.is_some() { return Err(ValueError::invariant("IFC4 list argument already retained").into()); }
                payload.1 = Some(value); self.phase = 37;
            }
            return Ok(None);
        }
        if self.phase == 37 {
            IssuedIfc4ArgumentLink::close_slot(&mut self.argument, graph, read, cx)?;
            if self.argument.is_none() { self.phase = 9; }
            return Ok(None);
        }
        if self.phase == 19 {`);
rep("                self.text_kind = match value {",`                if let Part21Value::List(items) = value {
                    if !items.is_empty() { self.phase = 35; return Ok(None); }
                }
                self.text_kind = match value {`);
rep('            _ => return Err(ValueError::invariant("IFC4 entity link already transferred").into()),',`            35 => {
                self.argument = IssuedIfc4ArgumentLink::new(graph, read, self.revision, self.row, 0, self.index, cx)?;
                if self.argument.is_some() { self.phase = 36; }
            }
            _ => return Err(ValueError::invariant("IFC4 entity link already transferred").into()),`);
rep("        if let Some(owner) = self.typed.as_ref() { return owner.close_demand(bytes); }","        if let Some(owner) = self.argument.as_ref() { return owner.close_demand(bytes); }\n        if let Some(owner) = self.typed.as_ref() { return owner.close_demand(bytes); }");
rep("        if owner.typed.is_some() {",`        if owner.argument.is_some() {
            let step = IssuedIfc4ArgumentLink::close_slot(&mut owner.argument, graph, read, cx)?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if owner.typed.is_some() {`);
s=head+body+tail;let next=h(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
