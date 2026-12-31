from pathlib import Path
import json
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules")
hist=base/"📡️spr/📜️history"
changes={}
def load(p):
    if p not in changes: changes[p]=p.read_text()
    return changes[p]
def replace(p, old, new, count=1):
    s=load(p)
    if s.count(old)<count: raise RuntimeError(f"missing anchor in {p}: {old[:100]}")
    changes[p]=s.replace(old,new,count)

schema=hist/"🧬️schema/🦀️.rs"
replace(schema, "    pub transaction: Option<protocol::mutation::TransactionRef>,\n}", "    pub transaction: Option<protocol::mutation::TransactionRef>,\n    /// 🗂️ The canonical stored-reference line of this exact forward operation.\n    pub references: Option<String>,\n}")
replace(schema, "                transaction: envelope.transaction.clone(),", "                transaction: envelope.transaction.clone(),\n                references: envelope.references.clone(),")

codec=hist/"⚙️codec/✏️op-and-edit-payloads/🦀️.rs"
replace(codec,"Ok(HistoryOpMeta { op_id, dependencies, base_version, author_id, hlt, undo_policy, payload_hash, group_id, origin, messages, transaction })","Ok(HistoryOpMeta { op_id, dependencies, base_version, author_id, hlt, undo_policy, payload_hash, group_id, origin, messages, transaction, references: None })")
replace(codec,"    if edit.meta.is_some() {\n        presence |= 1 << 4;\n    }","    if edit.meta.is_some() {\n        presence |= 1 << 4;\n    }\n    let references = edit.meta.as_ref().is_some_and(|metas| metas.iter().any(|meta| meta.references.is_some()));\n    if references { presence |= 1 << 2; }")
replace(codec,"            write_op_meta(&mut out, meta, dict, edit_ordinal_of).await?;","            write_op_meta(&mut out, meta, dict, edit_ordinal_of).await?;\n            if references { write_reference_sidecar(&mut out, meta.references.as_deref())?; }")
replace(codec,"    if presence & 0b1100 != 0 {\n        return Err(ProtocolError::Malformed { what: \"edit presence\", offset: 0, detail: \"bits 2 and 3 are unassigned\".into() });\n    }","    if presence & 8 != 0 || presence & 4 != 0 && presence & 16 == 0 {\n        return Err(ProtocolError::Malformed { what: \"edit presence\", offset: 0, detail: \"invalid reference sidecar flags\".into() });\n    }")
replace(codec,"            metas.push(read_op_meta(&mut input, dict, ordinal_to_id).await?);","            let mut meta = read_op_meta(&mut input, dict, ordinal_to_id).await?;\n            if presence & 4 != 0 { meta.references = read_reference_sidecar(&mut input)?; }\n            metas.push(meta);")
helper='''fn reference_line_valid(line: &str) -> bool {
    line.len() <= protocol::mutation::ENVELOPE_REFERENCES_MAXIMUM_BYTES && (line.is_empty() || protocol::mutation::StoredReference::is_canonical_line(line))
}

fn write_reference_sidecar(out: &mut ByteWriter, line: Option<&str>) -> Result<(), ProtocolError> {
    match line {
        None => out.write_varint_u64(0),
        Some(line) => {
            if !reference_line_valid(line) { return Err(ProtocolError::Malformed { what: "reference sidecar", offset: 0, detail: "invalid reference line".into() }); }
            out.write_varint_u64(line.len() as u64 + 1);
            out.write_bytes(line.as_bytes());
        }
    }
    Ok(())
}

fn read_reference_sidecar(input: &mut ByteReader<'_>) -> Result<Option<String>, ProtocolError> {
    let start = input.position();
    let value = input.read_varint_u64()?;
    let used = input.position() - start;
    if used > 1 && value < (1u64 << (7 * (used - 1))) { return Err(ProtocolError::Malformed { what: "reference sidecar", offset: start as u64, detail: "noncanonical length".into() }); }
    if value == 0 { return Ok(None); }
    let length = usize::try_from(value - 1).map_err(|_| ProtocolError::LimitExceeded("reference sidecar length exceeds platform"))?;
    if length > protocol::mutation::ENVELOPE_REFERENCES_MAXIMUM_BYTES { return Err(ProtocolError::LimitExceeded("reference sidecar exceeds maximum")); }
    let line = std::str::from_utf8(input.read_bytes(length)?).map_err(|_| ProtocolError::Malformed { what: "reference sidecar", offset: start as u64, detail: "invalid UTF-8".into() })?;
    if !reference_line_valid(line) { return Err(ProtocolError::Malformed { what: "reference sidecar", offset: start as u64, detail: "invalid reference line".into() }); }
    Ok(Some(line.to_string()))
}

'''
replace(codec,"        Some(metas)\n    } else {\n        None\n    };\n    Ok(HistoryEdit","        if presence & 4 != 0 && !metas.iter().any(|meta| meta.references.is_some()) { return Err(ProtocolError::Malformed { what: \"reference sidecar\", offset: input.position() as u64, detail: \"empty sidecar section\".into() }); }\n        Some(metas)\n    } else {\n        None\n    };\n    Ok(HistoryEdit")
replace(codec,"    Ok(HistoryEdit { id, actor, started_at, finished_at, verb, line, ops, inverse, meta, lane })","    if input.remaining() != 0 { return Err(ProtocolError::Malformed { what: \"edit\", offset: input.position() as u64, detail: \"trailing bytes\".into() }); }\n    Ok(HistoryEdit { id, actor, started_at, finished_at, verb, line, ops, inverse, meta, lane })")
replace(codec,"pub async fn encode_edit(",helper+"pub async fn encode_edit(")
replace(codec,"bits 2-3 unassigned and refused,","bit2 reference sidecars, bit3 unassigned and refused,")

native=hist/"🛬️decode/🧾️metadata/🦀️.rs"
replace(native,"RetainedWireByteSource,OriginalWireSourceIdentity","RetainedWireByteSource,OriginalWireSourceIdentity,RetainedWireFieldDecode")
replace(native,"pub transaction_id:Option<String>,pub transaction_tool:Option<String>,","pub transaction_id:Option<String>,pub transaction_tool:Option<String>,pub references:Option<String>,")
replace(native,"id_target:u8,presence:u8,remaining:usize","id_target:u8,presence:u8,sidecar:bool,remaining:usize")
replace(native,"partial:ManuallyDrop<Option<RetainedHistoryOpMetaPartial>>,id:","partial:ManuallyDrop<Option<RetainedHistoryOpMetaPartial>>,reference:ManuallyDrop<Option<RetainedWireFieldDecode>>,id:")
replace(native,"limits:HistoryReadLimits,control:&NativeDecodeControl<'_>,g:RetainedCloneGrant)","limits:HistoryReadLimits,control:&NativeDecodeControl<'_>,sidecar:bool,g:RetainedCloneGrant)")
replace(native,"next_phase:0,id_target:0,presence:0,remaining:0","next_phase:0,id_target:0,presence:0,sidecar,remaining:0")
replace(native,"transaction_id:None,transaction_tool:None}","transaction_id:None,transaction_tool:None,references:None}")
replace(native,")),id:ManuallyDrop::new(None),dependencies:", ")),reference:ManuallyDrop::new(None),id:ManuallyDrop::new(None),dependencies:")
replace(native,"self.phase==25&&!self.closing","self.phase==27&&!self.closing")
replace(native,"self.id.is_none()&&self.dependencies.is_none()","self.reference.is_none()&&self.id.is_none()&&self.dependencies.is_none()")
replace(native,"  if let Some(id)=self.id.as_ref(){return nested(id.demands(source,prior,body)?)}","   if let Some(field)=self.reference.as_ref(){return nested(if self.closing{field.close_demands()}else{field.demands(source,body)?})}\n  if let Some(id)=self.id.as_ref(){return nested(id.demands(source,prior,body)?)}")
replace(native,"  if self.id.is_some(){if self.id.as_ref().unwrap().terminal_is_empty()","  if let Some(field)=self.reference.as_mut(){if field.terminal_is_empty(){drop(self.reference.take());let line=self.partial.as_ref().unwrap().references.as_deref().unwrap_or(\"\");if !line.is_empty()&&!protocol::mutation::StoredReference::is_canonical_line(line){return Err(fault(\"original metadata reference line is not canonical\").into())}self.phase=27;self.publish(g,metadata())?;return Ok(RetainedHistoryOpMetaStep::Progress)}let result=if field.is_ready(){field.take_text_into(&mut self.partial.as_mut().unwrap().references,child)}else{field.advance(source,child)};let receipt=field.take_receipt();let status=self.accept(g,child,receipt)?;result?;return Ok(status)}\n  if self.id.is_some(){if self.id.as_ref().unwrap().terminal_is_empty()")
replace(native,"   24=>return self.start_id(source,dictionary,prior,5,25,g),\n   _=>",'''   24=>return self.start_id(source,dictionary,prior,5,25,g),
   25=>{if !self.sidecar{self.phase=27}else{let start=self.position;let mut position=start;let value=scalar(source,&mut position,self.end)?;let used=position-start;if used>1&&value<(1u64<<(7*(used-1))){return Err(fault("original metadata reference length is noncanonical").into())}if value==0{self.position=position;self.phase=27}else{let length=usize::try_from(value-1).map_err(|_|fault("original metadata reference length exceeds platform"))?;if length>protocol::mutation::ENVELOPE_REFERENCES_MAXIMUM_BYTES||length>self.limits.maximum_text_bytes as usize{return Err(fault("original metadata references exceed declared limit").into())}let end=position.checked_add(length).filter(|end|*end<=self.end).ok_or_else(||fault("original metadata references are truncated"))?;*self.reference=Some(RetainedWireFieldDecode::new_range(source,(position,end),true)?);self.position=end;self.phase=26}}},
   _=>''')
replace(native,"transaction:if self.presence&128!=0{Some(TransactionRef", "references:p.references.take(),transaction:if self.presence&128!=0{Some(TransactionRef")
replace(native,"pub fn cancel(&mut self){self.closing=true;if let Some(id)", "pub fn cancel(&mut self){self.closing=true;if let Some(field)=self.reference.as_mut(){field.cancel()}if let Some(id)")
replace(native,"  if let Some(id)=self.id.as_mut(){if id.terminal_is_empty()", "   if let Some(field)=self.reference.as_mut(){if field.terminal_is_empty(){drop(self.reference.take());self.publish(g,metadata())?;return Ok(RetainedHistoryOpMetaStep::Progress)}field.close_step(&mut effect.nested(child))?;let receipt=field.take_receipt();return self.accept(g,child,receipt)}\n  if let Some(id)=self.id.as_mut(){if id.terminal_is_empty()")
replace(native,"ManuallyDrop::drop(&mut self.partial);ManuallyDrop::drop(&mut self.id);", "ManuallyDrop::drop(&mut self.partial);ManuallyDrop::drop(&mut self.reference);ManuallyDrop::drop(&mut self.id);")

edit=hist/"🛬️decode/🧵️edit/🦀️.rs"
replace(edit,"if presence&12!=0{return Err(fault(\"original edit presence contains unassigned bits\").into())}", "if presence&8!=0||presence&4!=0&&presence&16==0{return Err(fault(\"original edit reference flags are invalid\").into())}")
replace(edit,"line_present:bool,op_lane:u8","line_present:bool,sidecar_present:bool,op_lane:u8")
replace(edit,"line_present:false,op_lane:0","line_present:false,sidecar_present:false,op_lane:0")
replace(edit,"   15=>{let result=self.metas.as_mut()","   15=>{if self.presence&4!=0&&!self.sidecar_present{return Err(fault(\"original edit has an empty reference sidecar section\").into())}let result=self.metas.as_mut()")
replace(edit,"   16=>{self.last_work=0;","   16=>{self.sidecar_present|=self.partial.as_ref().unwrap().pending_meta.as_ref().is_some_and(|meta|meta.references.is_some());self.last_work=0;")
replace(edit,"RetainedHistoryOpMetaDecode::admit(source,(self.position,self.end),self.limits,control,child)", "RetainedHistoryOpMetaDecode::admit(source,(self.position,self.end),self.limits,control,self.presence&4!=0,child)")
tests=hist/"🛬️decode/🧾️metadata/🧪️tests/🦀️.rs"
replace(tests,"RetainedHistoryOpMetaDecode::admit(&source,(1,end),limits,&control,denied)","RetainedHistoryOpMetaDecode::admit(&source,(1,end),limits,&control,false,denied)")
replace(tests,"RetainedHistoryOpMetaDecode::admit(&source,(1,end),limits,&control,g)","RetainedHistoryOpMetaDecode::admit(&source,(1,end),limits,&control,false,g)")

p=hist/"🧪️tests/🔬️unit/🦀️.rs"
replace(p,"                    transaction: Some(protocol::mutation::TransactionRef { id: \"tx-0123456789abcdef\".to_string(), tool: \"s.puzzle.2d#select\".to_string() }),","                    transaction: Some(protocol::mutation::TransactionRef { id: \"tx-0123456789abcdef\".to_string(), tool: \"s.puzzle.2d#select\".to_string() }),\n                    references: None,")
p=hist/"🧪️tests/🔬️unit/⚔️conflicts-and-messages/🦀️.rs"
replace(p,"        transaction: None,\n        messages: vec![","        transaction: None,\n        references: None,\n        messages: vec![")
replace(p,"messages: Vec::new(), transaction: None };","messages: Vec::new(), transaction: None, references: None };")
p=base/"🏪️store/🚪️io/📝️text/🛂️history-messages-and-persisted-validation/🦀️.rs"
replace(p,"        transaction: meta.transaction.clone(),\n        messages: messages.into_iter().collect(),","        transaction: meta.transaction.clone(),\n        references: None,\n        messages: messages.into_iter().collect(),")
p=base/"🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs"
replace(p,"        let(actor,_)=original_actor.admit_clone(effect).result.map_err(ValueError::into_message)?;","        let(actor,_)=original_actor.admit_clone(effect).result.map_err(ValueError::into_message)?;\n        let references = match meta.and_then(|meta| meta.references.as_ref()) { Some(line) => Some(line.admit_clone(effect).result.map_err(ValueError::into_message)?.0), None => None };")
replace(p,"            references: None,\n        }","            references,\n        }")
p=base/"🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📦️staged-custody/🦀️.rs"
replace(p,"entry.accepted && entry.secured && entry.operations.values().all(|expected| envelopes.iter().any(|envelope| envelope == expected))","entry.accepted && entry.secured && entry.operations.values().all(|expected| envelopes.iter().any(|envelope| envelope.mutation_id == expected.mutation_id && envelope.document_id == expected.document_id && envelope.actor == expected.actor && envelope.dependencies == expected.dependencies && envelope.diff == expected.diff && envelope.timestamp == expected.timestamp && envelope.verb == expected.verb && envelope.line == expected.line && envelope.references == expected.references))")

p=Path("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🦀️.rs")
replace(p,"    fn parse_one(text: &str) -> Option<Self> {","    /// ✅️ Checks canonical reference ordering without allocating a parsed list.\n    pub fn is_canonical_line(line: &str) -> bool {\n        if line.is_empty() || line.len() > ENVELOPE_REFERENCES_MAXIMUM_BYTES { return false; }\n        let mut previous = None;\n        for part in line.split(\",\") {\n            let Some(reference) = Self::parse_one(part) else { return false };\n            let key = reference.order();\n            if previous.is_some_and(|last| last >= key) { return false; }\n            previous = Some(key);\n        }\n        true\n    }\n\n    fn parse_one(text: &str) -> Option<Self> {")
replace(p,"size.to_string() == digits","digits.bytes().all(|byte| byte.is_ascii_digit()) && !digits.starts_with(\"0\")")
replace(p,"*side > 0 && side.to_string() == digits","*side > 0 && digits.bytes().all(|byte| byte.is_ascii_digit()) && !digits.starts_with(\"0\")")

p=hist/"🧪️tests/🔬️unit/📜️text-grammar-and-payloads/🦀️.rs"
s=load(p)
s += '''
#[semio_framework_async_macros::async_test]
async fn per_operation_reference_sidecars_round_trip() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️reference-sidecar/🔣️.json")).unwrap();
    let line = fixture["cases"][2]["references"].as_str().unwrap().to_string();
    let edit = HistoryEdit { line: None, id: "references".into(), actor: None, started_at: "2024-02-01T00:00:00Z".into(), finished_at: None, verb: None,
        ops: vec![OpPayload { text: None, binary: Some(vec![1]) }, OpPayload { text: None, binary: Some(vec![2]) }, OpPayload { text: None, binary: Some(vec![3]) }].into(),
        inverse: Default::default(), lane: None,
        meta: Some(vec![HistoryOpMeta { references: None, ..Default::default() }, HistoryOpMeta { references: Some(String::new()), ..Default::default() }, HistoryOpMeta { references: Some(line), ..Default::default() }].into()) };
    let mut dictionary = DictBuilder::new();
    let payload = encode_edit(&edit, &mut dictionary, |_| None).await.unwrap();
    assert_eq!(payload[1] & 4, 4);
    let encoded = fixture["cases"][2]["bytes"].as_str().unwrap();
    let expected: Vec<u8> = encoded.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    assert!(payload.ends_with(&expected));
    let mut reader = DictReader::new();
    reader.extend(0, dictionary.entries_since(0).to_vec()).unwrap();
    let decoded = decode_edit(&payload, &reader, |ord| Err(ProtocolError::DictMiss(ord as u32))).await.unwrap();
    assert_eq!(decoded, edit);
}
'''
changes[p]=s
fixture=hist/"🧪️tests/🧫️reference-sidecar/🔣️.json"
changes[fixture]=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧫️history-reference-sidecar.json").read_text()
for p,s in changes.items():
    p.parent.mkdir(parents=True,exist_ok=True)
    p.write_text(s)
print("updated",len(changes),"files")
