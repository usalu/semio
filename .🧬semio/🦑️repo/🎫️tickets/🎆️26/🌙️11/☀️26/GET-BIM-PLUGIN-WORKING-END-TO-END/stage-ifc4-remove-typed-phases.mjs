import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-stdio-remove-obsolete-typed-row-phases-delta",old="1e8e3b0237f978d6066ea084fd275c987ec03056a8f774ce62862974b7f11c8e",live="99575249c8063c1326003b3b7fa7065c4674631d2870fce1d8d4f0aadb330844";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-stdio-nested-typed-argument-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");let a=s.indexOf("pub struct IssuedIfc4EntityLink"),b=s.indexOf("enum IssuedIfc4RowsPhase",a);if(a<0||b<0)throw Error("anchor");let body=s.slice(a,b);function rep(a,b){if(body.split(a).length!==2)throw Error("replacement "+a);body=body.replace(a,b)}
rep(", typed: Option<Ifc4TypedReceiver>, typed_children: Option<Ifc4AggregateReceiver>, typed_extent: usize, typed_index: usize","");
rep(", typed: None, typed_children: None, typed_extent: 0, typed_index: 0","");
rep("if self.text.is_none() { self.phase = if self.text_kind == 4 { 21 } else { 9 }; }","if self.text.is_none() { self.phase = 9; }");
let i=body.indexOf("        if self.phase == 34 {"),j=body.indexOf("        if !cx.charge_work_unit()",i);if(i<0||j<0)throw Error("cleanup");body=body.slice(0,i)+body.slice(j);
rep(`                    Part21Value::Typed { items, .. } => {
                        if items.is_empty() || items.len() > 1024 { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "IFC4 typed child count requires another lane").into()); }
                        self.typed_extent = items.len(); self.typed_index = 0; 4
                    }
`,"");
rep(' | (4, Part21Value::Typed { name: value, .. })','');
rep(`                        if self.text_kind == 4 {
                            if payload.0.is_some() { return Err(ValueError::invariant("IFC4 typed name already retained").into()); }
                            payload.0 = Some(value);
                        } else {
                            if payload.1.is_some() { return Err(ValueError::invariant("IFC4 entity text already retained").into()); }
                            payload.1 = Some(match self.text_kind { 1 => IfcValue::String(value), 2 => IfcValue::Enum(value), 3 => IfcValue::Binary(value), _ => unreachable!() });
                        }
                        self.phase = 19;`,`                        if payload.1.is_some() { return Err(ValueError::invariant("IFC4 entity text already retained").into()); }
                        payload.1 = Some(match self.text_kind { 1 => IfcValue::String(value), 2 => IfcValue::Enum(value), 3 => IfcValue::Binary(value), _ => unreachable!() });
                        self.phase = 19;`);
i=body.indexOf("            21 => {");j=body.indexOf("            35 => {",i);if(i<0||j<0)throw Error("typed phases");body=body.slice(0,i)+body.slice(j);
rep("        if let Some(owner) = self.typed.as_ref() { return owner.close_demand(bytes); }\n        if let Some(owner) = self.typed_children.as_ref() { return owner.close_demand(bytes); }\n","");
i=body.indexOf("        if owner.typed.is_some() {");j=body.indexOf("        if owner.text.is_some() {",i);if(i<0||j<0)throw Error("typed close");body=body.slice(0,i)+body.slice(j);
s=s.slice(0,a)+body+s.slice(b);
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
