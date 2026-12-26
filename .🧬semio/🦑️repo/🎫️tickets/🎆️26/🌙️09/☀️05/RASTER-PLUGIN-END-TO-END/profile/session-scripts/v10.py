import sys,shutil,pathlib
L,S,FIX=map(pathlib.Path,sys.argv[1:4])
def edit(rel,pairs,source=None):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy((source or L)/rel,p)
    p=S/'b'/rel;t=p.read_text()
    for old,new in pairs:
        assert t.count(old)==1,(rel,old[:90],t.count(old));t=t.replace(old,new)
    p.write_text(t)
edit('🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs',[('    pub fn has_reserved_slot(&self) -> bool {','    /// 🪑️ How many items the reserved pages still take without an allocation.\n    pub fn reserved_slots(&self) -> usize {\n        self.capacity - self.length\n    }\n    pub fn has_reserved_slot(&self) -> bool {')])
edit('🧰️framework/🔨️modules/🌱️value/📦️paged/🦀️.rs',[('    /// 🫳️ Places an octet only into already admitted canonical storage.\n','    /// 🪑️ How many octets the reserved pages still take without an allocation.\n    pub fn reserved_byte_slots(&self)->usize{self.bytes.reserved_slots()}\n    /// 🫳️ Places an octet only into already admitted canonical storage.\n')])
D='🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/🦀️.rs'
edit(D,[('   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Value(DslValue::Bytes(bytes))=&mut self.owned.scalar{','''   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Bytes64(bytes)=&mut self.owned.scalar{
    let budget=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
    let run=self.cursor.take_byte_run(remaining.min(BYTE_RUN_PAGE).min(grant.maximum_copy_bytes).min(budget).min(bytes.reserved_byte_slots()).min(self.range.1-self.range.0-self.position));
    if run>0{
     let start=self.range.0+self.position;
     match source.contiguous(start,run){Some(slice)=>{bytes.cold_push_slice(slice);},None=>for index in start..start+run{bytes.push_reserved_byte(source.byte_at(index).ok_or_else(||invalid("original record source byte is absent"))?)?}}
     self.position+=run;work=run as u128;copied_bytes=run;self.copy=if run==remaining{CopyPhase::Ready}else{CopyPhase::Bytes(remaining-run)};return Ok(())
    }
   }}}
   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Value(DslValue::Bytes(bytes))=&mut self.owned.scalar{''')])
M='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️mutation/🦀️.rs'
edit(M,[
 ('use semio_framework_value_native_owned::native_decoding::NativeConstructionStepResult;\n','use semio_framework_value_native_owned::native_decoding::NativeConstructionStepResult;\n\n/// 📄️ The most bytes and Work one batched receiving turn claims on an axis beyond what its next action demands.\nconst RECEIVING_PAGE_BYTES:usize=65_536;\n'),
 ('  let ready=cursor.is_ready();\n  let quoted=','  let ready=cursor.is_ready();\n  let mut batch=0;\n  let quoted='),
 ('''   let work=cursor.step_work_demand(source,body)?;
   let items=cursor.step_item_demand(source,body)?;
   let grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   Ok(Some((grant,semio_framework_value::invocation_extent(grant,work)?)))''','''   let items=cursor.step_item_demand(source,body)?;
   batch=cursor.step_work_demand(source,body)?.max((cx.fuel_remaining()/2).min(RECEIVING_PAGE_BYTES as u64));
   let page=|left:usize,needed:usize|(left/2).min(RECEIVING_PAGE_BYTES).max(needed);
   let grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:page(outer_grant.maximum_copy_bytes,demand.copy_bytes),maximum_capacity_bytes:page(outer_grant.maximum_capacity_bytes,demand.capacity_bytes),maximum_release_bytes:page(outer_grant.maximum_release_bytes,demand.release_bytes),maximum_depth:demand.depth};
   Ok(Some((grant,semio_framework_value::invocation_extent(grant,batch)?)))'''),
 ('    let turn=cursor.step(source,native,body,grant);\n','    let turn=cursor.step_batched(source,native,body,grant,batch);\n'),
],source=FIX)
