// 🎯️ Stages Rust SPR selected-media wire anchors; mount only together with callers and fixtures.
import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
const root = process.cwd();
const base = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel");
const changes = [
  {
    "f": "📨️app-command/🦀️.rs",
    "a": "//#region 🔖️AppCommand",
    "b": "/// 🎯️ Identifies one attachment at its complete canonical revision.\n#[derive(Debug, PartialEq, semio_framework_value::RetireOwned)]\npub enum MediaExportSelector {\n    Attachment { id: String, canonical_revision: [u8; 32] },\n}\n\n//#region 🔖️AppCommand"
  },
  {
    "f": "📨️app-command/🦀️.rs",
    "a": "        checkpoint_id: Option<String>,\n    },\n    PollMediaExport",
    "b": "        checkpoint_id: Option<String>,\n        selector: Option<MediaExportSelector>,\n    },\n    PollMediaExport"
  },
  {
    "f": "🦀️.rs",
    "a": "pub use app_command::AppCommand;",
    "b": "pub use app_command::{AppCommand, MediaExportSelector};"
  },
  {
    "f": "🗜️codec/🦀️.rs",
    "a": "use super::{AppCommand, AppDocumentIdentity,",
    "b": "use super::{AppCommand, MediaExportSelector, AppDocumentIdentity,"
  },
  {
    "f": "🗜️codec/📤️command-encoder/🦀️.rs",
    "a": "AppCommand::SubmitMediaExport { seq, port, expected_parent_document_id, expected_base_revision, checkpoint_id } => {\n            out.byte(37)?;",
    "b": "AppCommand::SubmitMediaExport { seq, port, expected_parent_document_id, expected_base_revision, checkpoint_id, selector } => {\n            if let Some(MediaExportSelector::Attachment { id, .. }) = selector {\n                if checkpoint_id.is_some() || id.is_empty() || id.len() > 4096 {\n                    return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(\"plugin.command-media-selector\"), \"selected attachment identity or checkpoint is invalid\"));\n                }\n            }\n            out.byte(37)?;"
  },
  {
    "f": "🗜️codec/📤️command-encoder/🦀️.rs",
    "a": "            if let Some(id)=checkpoint_id{out.string(id)?;}\n        }",
    "b": "            if let Some(id)=checkpoint_id{out.string(id)?;}\n            match selector {\n                None => out.byte(0)?,\n                Some(MediaExportSelector::Attachment { id, canonical_revision }) => { out.byte(1)?; out.string(id)?; out.write(canonical_revision)?; }\n            }\n        }"
  },
  {
    "f": "🗜️codec/📥️command-decoder/🦀️.rs",
    "a": "        37 => AppCommand::SubmitMediaExport {\n            seq: protocol::read_varint_u64(bytes, &mut pos)?,\n            port: protocol::read_str(bytes, &mut pos)?,\n            expected_parent_document_id: protocol::read_str(bytes, &mut pos)?,\n            expected_base_revision: protocol::read_varint_u64(bytes, &mut pos)?,\n            checkpoint_id: read_export_checkpoint(bytes,&mut pos)?,\n        },",
    "b": "        37 => {\n            let seq = protocol::read_varint_u64(bytes, &mut pos)?;\n            let port = protocol::read_str(bytes, &mut pos)?;\n            let expected_parent_document_id = protocol::read_str(bytes, &mut pos)?;\n            let expected_base_revision = protocol::read_varint_u64(bytes, &mut pos)?;\n            let checkpoint_id = read_export_checkpoint(bytes, &mut pos)?;\n            let selector = read_media_selector(bytes, &mut pos)?;\n            if checkpoint_id.is_some() && selector.is_some() { return Err(malformed(\"media export selector\", pos as u64, \"checkpoint and attachment are mutually exclusive\")); }\n            AppCommand::SubmitMediaExport { seq, port, expected_parent_document_id, expected_base_revision, checkpoint_id, selector }\n        },"
  },
  {
    "f": "🗜️codec/📥️command-decoder/🦀️.rs",
    "a": "fn read_export_checkpoint(",
    "b": "fn read_media_selector(bytes: &[u8], pos: &mut usize) -> Result<Option<MediaExportSelector>, protocol::ProtocolError> {\n    let tag = *bytes.get(*pos).ok_or_else(|| malformed(\"media export selector\", *pos as u64, \"truncated selector\"))?;\n    *pos += 1;\n    match tag {\n        0 => Ok(None),\n        1 => {\n            let length = protocol::read_varint_u64(bytes, pos)?;\n            if length == 0 || length > 4096 { return Err(malformed(\"media export selector\", *pos as u64, \"attachment identity exceeds its bound\")); }\n            let end = pos.checked_add(length as usize).ok_or_else(|| malformed(\"media export selector\", *pos as u64, \"identity length overflow\"))?;\n            let id = std::str::from_utf8(bytes.get(*pos..end).ok_or_else(|| malformed(\"media export selector\", *pos as u64, \"truncated identity\"))?).map_err(|_| malformed(\"media export selector\", *pos as u64, \"identity is not UTF-8\"))?.to_owned();\n            *pos = end;\n            let end = pos.checked_add(32).ok_or_else(|| malformed(\"media export selector\", *pos as u64, \"revision length overflow\"))?;\n            let canonical_revision = bytes.get(*pos..end).ok_or_else(|| malformed(\"media export selector\", *pos as u64, \"truncated revision\"))?.try_into().expect(\"exact revision length\");\n            *pos = end;\n            Ok(Some(MediaExportSelector::Attachment { id, canonical_revision }))\n        }\n        _ => Err(malformed(\"media export selector\", *pos as u64, \"selector must be zero or one\")),\n    }\n}\n\nfn read_export_checkpoint("
  },
  {
    "f": "🧩️command-decode/🦀️.rs",
    "a": "use super::{AppCommand, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS",
    "b": "use super::{AppCommand, MediaExportSelector, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS"
  },
  {
    "f": "🧩️command-decode/🎟️original/🦀️.rs",
    "a": "selection:Option<u8>,ops:Vec<Vec<u8>>",
    "b": "selection:Option<u8>,selector_tag:Option<u8>,revision:[u8;32],revision_index:usize,revision_byte:Option<u8>,ops:Vec<Vec<u8>>"
  },
  {
    "f": "🧩️command-decode/🎟️original/🦀️.rs",
    "a": "enum Atom{Bytes(usize),Text(usize),Number(usize),Ordinal(u8),Ops,Archive,Finish}",
    "b": "enum Atom{Bytes(usize),Text(usize),Number(usize),Ordinal(u8),Selector,Revision,Ops,Archive,Finish}"
  },
  {
    "f": "🧩️command-decode/🎟️original/🦀️.rs",
    "a": "37=>match i{0=>Text(0),1=>Text(1),2=>Number(0),3=>Ordinal(1),4 if self.selection==Some(1)=>Text(2),_=>Finish}",
    "b": "37=>match i{0=>Text(0),1=>Text(1),2=>Number(0),3=>Ordinal(1),4 if self.selection==Some(1)=>Text(2),_=>{let offset=4+usize::from(self.selection==Some(1));match i-offset{0=>Selector,1 if self.selector_tag==Some(1)=>Text(3),2 if self.selector_tag==Some(1)=>Revision,_=>Finish}}}"
  },
  {
    "f": "🧩️command-decode/🎟️original/🦀️.rs",
    "a": "if text&&self.tag==Some(37)&&index==2&&(self.field.bytes().unwrap().is_empty()||self.field.characters().unwrap()>512){return Err(invalid(\"checkpoint identity exceeds its exact text authority\"))}",
    "b": "if text&&self.tag==Some(37)&&((index==2&&(self.field.bytes().unwrap().is_empty()||self.field.characters().unwrap()>512))||(index==3&&self.field.bytes().unwrap().is_empty())){return Err(invalid(\"media export identity exceeds its exact text authority\"))}"
  },
  {
    "f": "🧩️command-decode/🎟️original/🦀️.rs",
    "a": "if self.original.tag==Some(37)&&index==2{2048}else{APP_COMMAND_FIELD_MAXIMUM_BYTES}",
    "b": "if self.original.tag==Some(37)&&index==2{2048}else if self.original.tag==Some(37)&&index==3{4096}else{APP_COMMAND_FIELD_MAXIMUM_BYTES}"
  },
  {
    "f": "🧩️command-decode/🎟️original/🦀️.rs",
    "a": "Atom::Ops=>self.original.ops(&mut self.reader,cx)?",
    "b": "Atom::Selector=>{if let Some(value)=self.original.selector_tag{if value>1||value==1&&self.original.selection==Some(1){return Err(invalid(\"invalid or conflicting media export selector\"))}true}else{if self.reader.source_page_exhausted(){debit(self.reader.release_consumed_source_step(grant,work),cx)?}else{debit(self.reader.read_byte_source_step(&mut self.original.selector_tag,grant,work),cx)?}false}},Atom::Revision=>{if self.original.revision_index==32{true}else if self.original.revision_byte.is_some(){if pay(cx,size_of::<Option<u8>>()+size_of::<u8>()+size_of::<usize>(),1)?{self.original.revision[self.original.revision_index]=self.original.revision_byte.take().unwrap();self.original.revision_index+=1}false}else{if self.reader.source_page_exhausted(){debit(self.reader.release_consumed_source_step(grant,work),cx)?}else{debit(self.reader.read_byte_source_step(&mut self.original.revision_byte,grant,work),cx)?}false}},Atom::Ops=>self.original.ops(&mut self.reader,cx)?"
  },
  {
    "f": "🧩️command-decode/🎟️original/🏗️.rs",
    "a": "checkpoint_id:self.texts[2].take()},",
    "b": "checkpoint_id:self.texts[2].take(),selector:if self.selector_tag==Some(1){Some(MediaExportSelector::Attachment{id:self.texts[3].take().unwrap(),canonical_revision:self.revision})}else{None}},"
  },
  {
    "f": "🧩️command-decode/🧾️command-owner/🦀️.rs",
    "a": "    MediaExportHandle { seq: u64, kind: u8, decode: PagedMediaExportHandleDecode },",
    "b": "    MediaExportSubmitSelector { seq:u64,port:Option<String>,expected_parent_document_id:Option<String>,expected_base_revision:u64,checkpoint_id:Option<String> },\n    MediaExportSubmitAttachment { seq:u64,port:Option<String>,expected_parent_document_id:Option<String>,expected_base_revision:u64 },\n    MediaExportSubmitAttachmentRevision { seq:u64,port:Option<String>,expected_parent_document_id:Option<String>,expected_base_revision:u64,id:Option<String>,revision:[u8;32],index:usize },\n    MediaExportHandle { seq: u64, kind: u8, decode: PagedMediaExportHandleDecode },"
  },
  {
    "f": "🧩️command-decode/🧭️command-cursor/🦀️.rs",
    "a": "0=>Some(AppCommand::SubmitMediaExport{seq,port:port.take().unwrap(),expected_parent_document_id:expected_parent_document_id.take().unwrap(),expected_base_revision,checkpoint_id:None})",
    "b": "0=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitSelector{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id:None};None}"
  },
  {
    "f": "🧩️command-decode/🧭️command-cursor/🦀️.rs",
    "a": "                Some(AppCommand::SubmitMediaExport{seq,port:port.take().unwrap(),expected_parent_document_id:expected_parent_document_id.take().unwrap(),expected_base_revision,checkpoint_id:Some(checkpoint_id)})",
    "b": "                self.state=PagedAppCommandDecodeState::MediaExportSubmitSelector{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id:Some(checkpoint_id)};\n                None"
  },
  {
    "f": "🧩️command-decode/🧭️command-cursor/🦀️.rs",
    "a": "            PagedAppCommandDecodeState::MediaExportHandle { seq, kind, mut decode } => match decode.step(&mut self.reader) {",
    "b": "            PagedAppCommandDecodeState::MediaExportSubmitSelector { seq, mut port, mut expected_parent_document_id, expected_base_revision, checkpoint_id } => {\n                let tag=match self.reader.read_byte(){Ok(tag)=>tag,Err(fault)=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitSelector{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id};return Err(fault)}};\n                match tag {\n                    0=>Some(AppCommand::SubmitMediaExport{seq,port:port.take().unwrap(),expected_parent_document_id:expected_parent_document_id.take().unwrap(),expected_base_revision,checkpoint_id,selector:None}),\n                    1 if checkpoint_id.is_none()=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitAttachment{seq,port,expected_parent_document_id,expected_base_revision};None},\n                    _=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitSelector{seq,port,expected_parent_document_id,expected_base_revision,checkpoint_id};return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new(\"plugin.command-media-selector\"),\"invalid or conflicting media export selector\"))}\n                }\n            }\n            PagedAppCommandDecodeState::MediaExportSubmitAttachment { seq, mut port, mut expected_parent_document_id, expected_base_revision } => {\n                let bytes=match self.reader.read_bounded_bytes(4096){Ok(bytes)=>bytes,Err(fault)=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitAttachment{seq,port,expected_parent_document_id,expected_base_revision};return Err(fault)}};\n                let id=match String::from_utf8(bytes){Ok(id) if !id.is_empty()=>id,Ok(id)=>{self.state=PagedAppCommandDecodeState::RejectedFields{fields:vec![port.take().unwrap().into_bytes(),expected_parent_document_id.take().unwrap().into_bytes(),id.into_bytes()]};return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new(\"plugin.command-media-selector\"),\"empty attachment identity\"))},Err(error)=>{self.state=PagedAppCommandDecodeState::RejectedFields{fields:vec![port.take().unwrap().into_bytes(),expected_parent_document_id.take().unwrap().into_bytes(),error.into_bytes()]};return Err(semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework,semio_framework_diagnostic::FaultCode::new(\"plugin.command-field-utf8\"),\"attachment identity is not UTF-8\"))}};\n                self.state=PagedAppCommandDecodeState::MediaExportSubmitAttachmentRevision{seq,port,expected_parent_document_id,expected_base_revision,id:Some(id),revision:[0;32],index:0};None\n            }\n            PagedAppCommandDecodeState::MediaExportSubmitAttachmentRevision { seq,mut port,mut expected_parent_document_id,expected_base_revision,mut id,mut revision,mut index } => {\n                let byte=match self.reader.read_byte(){Ok(byte)=>byte,Err(fault)=>{self.state=PagedAppCommandDecodeState::MediaExportSubmitAttachmentRevision{seq,port,expected_parent_document_id,expected_base_revision,id,revision,index};return Err(fault)}};\n                revision[index]=byte;index+=1;\n                if index==32{Some(AppCommand::SubmitMediaExport{seq,port:port.take().unwrap(),expected_parent_document_id:expected_parent_document_id.take().unwrap(),expected_base_revision,checkpoint_id:None,selector:Some(MediaExportSelector::Attachment{id:id.take().unwrap(),canonical_revision:revision})})}else{self.state=PagedAppCommandDecodeState::MediaExportSubmitAttachmentRevision{seq,port,expected_parent_document_id,expected_base_revision,id,revision,index};None}\n            }\n            PagedAppCommandDecodeState::MediaExportHandle { seq, kind, mut decode } => match decode.step(&mut self.reader) {"
  },
  {
    "f": "🧩️command-decode/🧭️command-cursor/🦀️.rs",
    "a": "AppCommand::SubmitMediaExport { port, expected_parent_document_id, checkpoint_id,.. } => {let mut fields=vec![port.into_bytes(),expected_parent_document_id.into_bytes()];if let Some(id)=checkpoint_id{fields.push(id.into_bytes());}fields}",
    "b": "AppCommand::SubmitMediaExport { port, expected_parent_document_id, checkpoint_id,selector,.. } => {let mut fields=vec![port.into_bytes(),expected_parent_document_id.into_bytes()];if let Some(id)=checkpoint_id{fields.push(id.into_bytes());}if let Some(MediaExportSelector::Attachment{id,..})=selector{fields.push(id.into_bytes());}fields}"
  },
  {
    "f": "🧩️command-decode/🧾️command-owner/🦀️.rs",
    "a": "(2, AppCommand::SubmitMediaExport { checkpoint_id, .. }) => checkpoint_id.take().map(String::into_bytes),",
    "b": "(2, AppCommand::SubmitMediaExport { checkpoint_id, selector, .. }) => checkpoint_id.take().or_else(||selector.as_mut().map(|MediaExportSelector::Attachment{id,..}|std::mem::take(id))).map(String::into_bytes),"
  },
  {
    "f": "🧩️command-decode/🧾️command-owner/🦀️.rs",
    "a": "(2, AppCommand::SubmitMediaExport { checkpoint_id, .. }) => *checkpoint_id=Some(String::from_utf8(field).expect(\"decoded checkpoint retains valid UTF-8\")),",
    "b": "(2, AppCommand::SubmitMediaExport { checkpoint_id, selector, .. }) => {let id=String::from_utf8(field).expect(\"decoded media identity retains valid UTF-8\");if let Some(MediaExportSelector::Attachment{id:target,..})=selector{*target=id}else{*checkpoint_id=Some(id)}},"
  },
  {
    "f": "🧩️command-decode/🎟️original/🧪️tests/🦀️.rs",
    "a": "checkpoint_id:Some(\"😀\".into())},AppCommand::SubmitMediaExport{seq:18,port:\"p\".into(),expected_parent_document_id:\"d\".into(),expected_base_revision:8,checkpoint_id:None}",
    "b": "checkpoint_id:Some(\"😀\".into()),selector:None},AppCommand::SubmitMediaExport{seq:18,port:\"p\".into(),expected_parent_document_id:\"d\".into(),expected_base_revision:8,checkpoint_id:None,selector:None}"
  },
  {
    "f": "🧪️tests/🔬️unit/📚️fixture-corpus-laws/🦀️.rs",
    "a": "expected_base_revision: 9_007_199_254_740_993,checkpoint_id:None })",
    "b": "expected_base_revision: 9_007_199_254_740_993,checkpoint_id:None,selector:None })"
  },
  {
    "f": "🧪️tests/🔬️unit/📚️fixture-corpus-laws/🦀️.rs",
    "a": "checkpoint_id:Some(\"checkpoint-港\".into())}),",
    "b": "checkpoint_id:Some(\"checkpoint-港\".into()),selector:None}),"
  },
  {
    "f": "🧩️command-decode/🎟️original/🧪️tests/🦀️.rs",
    "a": "#[test]\nfn a_field_larger_than_the_finite_stock_faults_typed_within_bounded_turns(){",
    "b": "#[test]\nfn selected_media_wire_validates_and_retires_originals(){\n let hex=\"2581808080808080100e7064662e6174746163686d656e7406646f632dceb181808080808080100001086e6f74652de6b8af0020000000000001808182838485868788898a8b8c8d8e8f9091929394959697\";let fixture:Vec<u8>=hex.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();\n let mut revision=[0u8;32];revision[1]=32;revision[7]=1;for (i,byte) in revision[8..].iter_mut().enumerate(){*byte=128+i as u8;}\n let shared=AppCommand::SubmitMediaExport{seq:9_007_199_254_740_993,port:\"pdf.attachment\".into(),expected_parent_document_id:\"doc-α\".into(),expected_base_revision:9_007_199_254_740_993,checkpoint_id:None,selector:Some(MediaExportSelector::Attachment{id:\"note-港\".into(),canonical_revision:revision})};\n let encoded=semio_framework_async::block_on(encode_app_command(&shared)).unwrap();assert_eq!(encoded.page_len(),1);assert_eq!(encoded.front_page().unwrap().as_slice(),fixture);run(&fixture,Some(&shared));\n let prefix=[37,1,1,b'p',1,b'd',8,0];\n let command=AppCommand::SubmitMediaExport{seq:1,port:\"p\".into(),expected_parent_document_id:\"d\".into(),expected_base_revision:8,checkpoint_id:None,selector:Some(MediaExportSelector::Attachment{id:\"港\".into(),canonical_revision:[7;32]})};\n let mut wire=prefix.to_vec();wire.extend([1,3,0xe6,0xb8,0xaf]);wire.extend([7;32]);\n run(&wire,Some(&command));run_encoded(&command);\n assert_eq!(semio_framework_async::block_on(decode_app_command(&wire)).unwrap(),command);\n for bad in [vec![2],vec![1,0],vec![1,1,0xff],vec![1,1,b'a'],vec![1,0x81,0x20]]{let mut bytes=prefix.to_vec();bytes.extend(bad);run(&bytes,None);assert!(semio_framework_async::block_on(decode_app_command(&bytes)).is_err())}\n let mut conflict=vec![37,1,1,b'p',1,b'd',8,1,1,b'c',1,1,b'a'];conflict.extend([0;32]);run(&conflict,None);assert!(semio_framework_async::block_on(decode_app_command(&conflict)).is_err());\n let maximum=AppCommand::SubmitMediaExport{seq:1,port:\"p\".into(),expected_parent_document_id:\"d\".into(),expected_base_revision:8,checkpoint_id:None,selector:Some(MediaExportSelector::Attachment{id:\"a\".repeat(4096),canonical_revision:[9;32]})};run_encoded(&maximum);\n let too_long=AppCommand::SubmitMediaExport{seq:1,port:\"p\".into(),expected_parent_document_id:\"d\".into(),expected_base_revision:8,checkpoint_id:None,selector:Some(MediaExportSelector::Attachment{id:\"a\".repeat(4097),canonical_revision:[9;32]})};assert!(semio_framework_async::block_on(encode_app_command(&too_long)).is_err());\n}\n#[test]\nfn a_field_larger_than_the_finite_stock_faults_typed_within_bounded_turns(){"
  }
];
const updated = new Map();
for (const {f,a,b} of changes) {
  const p = join(base,f);
  const s = updated.has(p) ? updated.get(p) : await readFile(p,'utf8');
  if (s.split(a).length !== 2) throw new Error('anchor is not unique: ' + f + ' / ' + a.slice(0,80));
  updated.set(p,s.replace(a,b));
}
if (process.argv.includes('--apply')) for (const [p,s] of updated) await writeFile(p,s);
else console.log('validated ' + changes.length + ' anchors in ' + updated.size + ' files; no files changed');
