import {readFileSync} from "node:fs";import {createHash} from "node:crypto";
const pin=JSON.parse(readFileSync(new URL("./channel-30-codec-pin.json",import.meta.url),"utf8")) as Record<string,string>;
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("codec anchor drift: "+a);return s.replace(a,b)}
export function build(){
 const m=new Map<string,{before:string,after:string}>();for(const [p,h] of Object.entries(pin)){const before=readFileSync(p,"utf8");if(createHash("sha256").update(before).digest("hex")!==h)throw Error("preimage drift "+p);m.set(p,{before,after:before})}
 const c=[...m].find(([p])=>p.endsWith("📨️app-command/🦀️.rs"))![1];
 c.after=one(c.after,"        checkpoint_id: Option<String>,\n        variant: u32,\n    },", "        checkpoint_id: Option<String>,\n        variant: u32,\n        window_id: Option<String>,\n        window_config_generation: Option<u64>,\n    },");
 const e=[...m].find(([p])=>p.endsWith("📤️command-encoder/🦀️.rs"))![1];
 e.after=one(e.after,"AppCommand::SubmitMediaExport { seq, port, expected_parent_document_id, expected_base_revision, checkpoint_id, variant } => {",`AppCommand::SubmitMediaExport { seq, port, expected_parent_document_id, expected_base_revision, checkpoint_id, variant, window_id, window_config_generation } => {
            if window_id.as_ref().is_some_and(|id| id.is_empty() || id.chars().count() > 512) || (window_config_generation.is_some() && window_id.is_none()) {
                return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new("plugin.media-export-window"), "invalid media export window authority"));
            }`);
 e.after=one(e.after,"            out.varint(u64::from(*variant))?;\n        }","            out.varint(u64::from(*variant))?;\n            out.string(window_id.as_deref().unwrap_or(\"\"))?;\n            out.byte(u8::from(window_config_generation.is_some()))?;\n            if let Some(generation) = window_config_generation { out.varint(*generation)?; }\n        }");
 const d=[...m].find(([p])=>p.endsWith("📥️command-decoder/🦀️.rs"))![1];
 const a=`        37 => AppCommand::SubmitMediaExport {
            seq: protocol::read_varint_u64(bytes, &mut pos)?,
            port: protocol::read_str(bytes, &mut pos)?,
            expected_parent_document_id: protocol::read_str(bytes, &mut pos)?,
            expected_base_revision: protocol::read_varint_u64(bytes, &mut pos)?,
            checkpoint_id: read_export_checkpoint(bytes,&mut pos)?,
            variant: u32::try_from(protocol::read_varint_u64(bytes, &mut pos)?).map_err(|_| malformed("channel media export variant", pos as u64, "variant exceeds u32"))?,
        },`;
 const z=`        37 => {
            let seq = protocol::read_varint_u64(bytes, &mut pos)?;
            let port = protocol::read_str(bytes, &mut pos)?;
            let expected_parent_document_id = protocol::read_str(bytes, &mut pos)?;
            let expected_base_revision = protocol::read_varint_u64(bytes, &mut pos)?;
            let checkpoint_id = read_export_checkpoint(bytes, &mut pos)?;
            let variant = u32::try_from(protocol::read_varint_u64(bytes, &mut pos)?).map_err(|_| malformed("channel media export variant", pos as u64, "variant exceeds u32"))?;
            let window = protocol::read_str(bytes, &mut pos)?;
            if window.chars().count() > 512 { return Err(malformed("media export window", pos as u64, "window identity exceeds its bound")); }
            let window_id = if window.is_empty() { None } else { Some(window) };
            let tag = *bytes.get(pos).ok_or_else(|| malformed("media export window generation", pos as u64, "truncated selector"))?; pos += 1;
            let window_config_generation = match tag {
                0 => None,
                1 if window_id.is_some() => Some(protocol::read_varint_u64(bytes, &mut pos)?),
                _ => return Err(malformed("media export window generation", pos as u64, "invalid window generation selector")),
            };
            AppCommand::SubmitMediaExport { seq, port, expected_parent_document_id, expected_base_revision, checkpoint_id, variant, window_id, window_config_generation }
        },`;
 d.after=one(d.after,a,z);
 const o=[...m].find(([p])=>p.endsWith("🎟️original/🦀️.rs"))![1];
 o.after=one(o.after,"selection:Option<u8>,ops:","selection:Option<u8>,window_selection:Option<u8>,ops:");
 o.after=one(o.after,"enum Atom{Bytes(usize),Text(usize),Number(usize),Ordinal(u8),Ops,Archive,Finish}","enum Atom{Bytes(usize),Text(usize),Number(usize),Ordinal(u8),WindowOrdinal,Ops,Archive,Finish}");
 o.after=one(o.after,"37=>match i{0=>Text(0),1=>Text(1),2=>Number(0),3=>Ordinal(1),4 if self.selection==Some(1)=>Text(2),4|5=>Number(1),_=>Finish},","37=>{let offset=usize::from(self.selection==Some(1));match i{0=>Text(0),1=>Text(1),2=>Number(0),3=>Ordinal(1),4 if offset==1=>Text(2),n if n==4+offset=>Number(1),n if n==5+offset=>Text(3),n if n==6+offset=>WindowOrdinal,n if n==7+offset&&self.window_selection==Some(1)=>Number(2),_=>Finish}},");
 o.after=one(o.after,"Atom::Ops=>self.original.ops","Atom::WindowOrdinal=>{if let Some(value)=self.original.window_selection{if value>1||value==1&&self.original.texts[3].as_ref().is_none_or(|id|id.is_empty()){return Err(invalid(\"invalid media export window generation selector\"))}true}else{if self.reader.source_page_exhausted(){debit(self.reader.release_consumed_source_step(grant,work),cx)?}else{debit(self.reader.read_byte_source_step(&mut self.original.window_selection,grant,work),cx)?}false}},Atom::Ops=>self.original.ops");
 o.after=one(o.after,"if text&&self.tag==Some(37)&&index==2&&(self.field.bytes().unwrap().is_empty()||self.field.characters().unwrap()>512)","if text&&self.tag==Some(37)&&((index==2&&self.field.bytes().unwrap().is_empty())||((index==2||index==3)&&self.field.characters().unwrap()>512))");
 o.after=one(o.after,"self.original.tag==Some(37)&&index==2{2048}","self.original.tag==Some(37)&&(index==2||index==3){2048}");
 const b=[...m].find(([p])=>p.endsWith("🎟️original/🏗️.rs"))![1];
 b.after=one(b.after,"checkpoint_id:self.texts[2].take(),variant:self.numbers[1].unwrap() as u32}","checkpoint_id:self.texts[2].take(),variant:self.numbers[1].unwrap() as u32,window_id:self.texts[3].take().filter(|id|!id.is_empty()),window_config_generation:if self.window_selection==Some(1){self.numbers[2].take()}else{None}}");
 const owner=[...m].find(([p])=>p.endsWith("🧾️command-owner/🦀️.rs"))![1];
 const definition="    MediaExportSubmitVariant { seq:u64,port:Option<String>,expected_parent_document_id:Option<String>,expected_base_revision:u64,checkpoint_id:Option<String> },";
 const fields="seq:u64,port:Option<String>,expected_parent_document_id:Option<String>,expected_base_revision:u64,checkpoint_id:Option<String>,variant:u32";
 owner.after=one(owner.after,definition,definition+"\n    MediaExportSubmitWindow { "+fields+" },\n    MediaExportSubmitWindowTag { "+fields+",window_id:Option<String> },\n    MediaExportSubmitWindowGeneration { "+fields+",window_id:Option<String> },");
 owner.after=one(owner.after,"            (2, AppCommand::SubmitMediaExport { checkpoint_id, .. }) => checkpoint_id.take().map(String::into_bytes),","            (2, AppCommand::SubmitMediaExport { checkpoint_id, .. }) => Some(checkpoint_id.take().map(String::into_bytes).unwrap_or_default()),\n            (3, AppCommand::SubmitMediaExport { window_id, .. }) => window_id.take().map(String::into_bytes),");
 owner.after=one(owner.after,'                    (2, AppCommand::SubmitMediaExport { checkpoint_id, .. }) => *checkpoint_id=Some(String::from_utf8(field).expect("decoded checkpoint retains valid UTF-8")),','                    (2, AppCommand::SubmitMediaExport { checkpoint_id, .. }) => *checkpoint_id=Some(String::from_utf8(field).expect("decoded checkpoint retains valid UTF-8")),\n                    (3, AppCommand::SubmitMediaExport { window_id, .. }) => *window_id=Some(String::from_utf8(field).expect("decoded window id retains valid UTF-8")),');
 const pc=[...m].find(([p])=>p.endsWith("🧭️command-cursor/🦀️.rs"))![1];
 pc.after=one(pc.after,"                Some(AppCommand::SubmitMediaExport{seq,port:port.take().unwrap(),expected_parent_document_id:expected_parent_document_id.take().unwrap(),expected_base_revision,checkpoint_id,variant})",`                self.state=PagedAppCommandDecodeState::MediaExportSubmitWindow{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant}; None`);
 const anchor="            PagedAppCommandDecodeState::MediaExportSubmitCheckpoint { seq,mut port,mut expected_parent_document_id,expected_base_revision } => {";
 const block=`            PagedAppCommandDecodeState::MediaExportSubmitWindow { seq,mut port,mut expected_parent_document_id,expected_base_revision,checkpoint_id,variant } => {
                let bytes=match self.reader.read_bounded_bytes(2048){Ok(bytes)=>bytes,Err(fault)=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitWindow{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant};return Err(fault)}};
                let id=match String::from_utf8(bytes){Ok(value)=>value,Err(error)=>{let mut fields=vec![port.take().unwrap().into_bytes(),expected_parent_document_id.take().unwrap().into_bytes(),error.into_bytes()];if let Some(id)=checkpoint_id{fields.push(id.into_bytes())}self.state=PagedAppCommandDecodeState::RejectedFields{fields};return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new("plugin.command-field-utf8"),"window identity is not valid UTF-8"))}};
                if id.chars().count()>512{let mut fields=vec![port.take().unwrap().into_bytes(),expected_parent_document_id.take().unwrap().into_bytes(),id.into_bytes()];if let Some(id)=checkpoint_id{fields.push(id.into_bytes())}self.state=PagedAppCommandDecodeState::RejectedFields{fields};return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new("plugin.command-window-identity"),"window identity exceeds its bound"))}
                self.state=PagedAppCommandDecodeState::MediaExportSubmitWindowTag{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id:Some(id)};None
            }
            PagedAppCommandDecodeState::MediaExportSubmitWindowTag { seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id } => {
                let tag=match self.reader.read_byte(){Ok(value)=>value,Err(fault)=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitWindowTag{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id};return Err(fault)}};
                match tag {
                    0=>Some(AppCommand::SubmitMediaExport{seq,port:port.unwrap(),expected_parent_document_id:expected_parent_document_id.unwrap(),expected_base_revision,checkpoint_id,variant,window_id:window_id.filter(|id|!id.is_empty()),window_config_generation:None}),
                    1 if window_id.as_ref().is_some_and(|id|!id.is_empty())=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitWindowGeneration{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id};None},
                    _=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitWindowTag{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id};return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new("plugin.command-window-generation"),"invalid window generation selector"))}
                }
            }
            PagedAppCommandDecodeState::MediaExportSubmitWindowGeneration { seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id } => {
                let generation=match self.reader.read_varint(){Ok(value)=>value,Err(fault)=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitWindowGeneration{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id,variant,window_id};return Err(fault)}};
                Some(AppCommand::SubmitMediaExport{seq,port:port.unwrap(),expected_parent_document_id:expected_parent_document_id.unwrap(),expected_base_revision,checkpoint_id,variant,window_id,window_config_generation:Some(generation)})
            }
`;
 pc.after=one(pc.after,anchor,block+anchor);
 const state="PagedAppCommandDecodeState::MediaExportSubmitVariant { port, expected_parent_document_id, .. }";
 pc.after=one(pc.after,state+" => Some(if port.is_some() { port } else { expected_parent_document_id }),",state+" | PagedAppCommandDecodeState::MediaExportSubmitWindow { port, expected_parent_document_id, .. } | PagedAppCommandDecodeState::MediaExportSubmitWindowTag { port, expected_parent_document_id, .. } | PagedAppCommandDecodeState::MediaExportSubmitWindowGeneration { port, expected_parent_document_id, .. } => Some(if port.is_some() { port } else { expected_parent_document_id }),");
 pc.after=one(pc.after,"if let PagedAppCommandDecodeState::MediaExportSubmitVariant { checkpoint_id, .. } = &mut self.state {",`if let PagedAppCommandDecodeState::MediaExportSubmitVariant { checkpoint_id, .. } | PagedAppCommandDecodeState::MediaExportSubmitWindow { checkpoint_id, .. } | PagedAppCommandDecodeState::MediaExportSubmitWindowTag { checkpoint_id, .. } | PagedAppCommandDecodeState::MediaExportSubmitWindowGeneration { checkpoint_id, .. } = &mut self.state {`);
 pc.after=one(pc.after,"        if let PagedAppCommandDecodeState::RejectedFields { fields } = &mut self.state {",`        if let PagedAppCommandDecodeState::MediaExportSubmitWindowTag { window_id, .. } | PagedAppCommandDecodeState::MediaExportSubmitWindowGeneration { window_id, .. } = &mut self.state {
            if let Some(text)=window_id.take(){let bytes=text.into_bytes();if bytes.len()>maximum_bytes{*window_id=Some(String::from_utf8(bytes).expect("window identity remains UTF-8"));return (false,0)}let released=bytes.len();drop(bytes);return (false,released)}
        }
        if let PagedAppCommandDecodeState::RejectedFields { fields } = &mut self.state {`);
 return m
}
if(import.meta.main)console.log(JSON.stringify({files:build().size}));
