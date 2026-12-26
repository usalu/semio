import sys,shutil,pathlib,re
L,S=map(pathlib.Path,sys.argv[1:3])
def edit(rel,pairs):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/rel,p)
    p=S/'b'/rel;t=p.read_text()
    for old,new in pairs:
        assert t.count(old)==1,(rel,old[:80],t.count(old));t=t.replace(old,new)
    p.write_text(t)
R='🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/'
t=(L/(R+'🦀️.rs')).read_text()
i=t.index('   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Bytes64(bytes)')
j=t.index('\n   if runs&',i+10)
k=t.index('\n   }}}\n',j)+len('\n   }}}')
old=t[i:k]
new='''   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Bytes64(bytes)=&mut self.owned.scalar{
    let budget=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
    let limit=remaining.min(BYTE_RUN_PAGE).min(grant.maximum_copy_bytes).min(budget);
    let (mut taken,mut born,mut spare)=(0,0usize,None);
    while taken<limit&&spare.is_none(){
     if bytes.reserved_byte_slots()==0{let capacity=bytes.byte_backing_demand()?.capacity_bytes;if capacity==0||capacity>grant.maximum_capacity_bytes.saturating_sub(born){break}born+=bytes.reserve_byte_backing(grant)?.retained_capacity_bytes;continue}
     let page=(limit-taken).min(bytes.reserved_byte_slots());
     let run=self.cursor.take_byte_run(page.min(self.range.1-self.range.0-self.position));
     let moved=if run>0{
      let start=self.range.0+self.position;
      match source.contiguous(start,run){Some(slice)=>{bytes.cold_push_slice(slice);},None=>for index in start..start+run{bytes.push_reserved_byte(source.byte_at(index).ok_or_else(||invalid("original record source byte is absent"))?)?}}
      self.position+=run;run
     }else{let (count,token)=self.cursor.replay_bytes(source,self.range,page,effect,&mut |byte|bytes.push_reserved_byte(byte)).map_err(pack)?;spare=token;count};
     if moved==0{break}
     taken+=moved;
    }
    if born>0{self.add_capacity(0,born)?;}
    if spare.is_some(){self.pending=spare;}
    if taken>0||born>0{work=(taken as u128).max(1);copied_bytes=taken;if taken>0{self.copy=if taken==remaining{CopyPhase::Ready}else{CopyPhase::Bytes(remaining-taken)};}return Ok(())}
   }}}
   if runs&&self.pending.is_none(){if let CopyPhase::Bytes(remaining)=self.copy{if let FieldValue::Value(DslValue::Bytes(bytes))=&mut self.owned.scalar{
    let budget=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
    let limit=remaining.min(BYTE_RUN_PAGE).min(grant.maximum_copy_bytes).min(budget).min(bytes.capacity()-bytes.len());
    let run=self.cursor.take_byte_run(limit.min(self.range.1-self.range.0-self.position));
    let (taken,spare)=if run>0{
     let start=self.range.0+self.position;
     match source.contiguous(start,run){Some(slice)=>bytes.extend_from_slice(slice),None=>for index in start..start+run{bytes.push(source.byte_at(index).ok_or_else(||invalid("original record source byte is absent"))?)}}
     self.position+=run;(run,None)
    }else{self.cursor.replay_bytes(source,self.range,limit,effect,&mut |byte|{bytes.push(byte);Ok(())}).map_err(pack)?};
    if spare.is_some(){self.pending=spare;}
    if taken>0{work=taken as u128;copied_bytes=taken;self.copy=if taken==remaining{CopyPhase::Ready}else{CopyPhase::Bytes(remaining-taken)};return Ok(())}
   }}}'''
print(old[:200].count('if runs'), len(old))
pairs=[(old,new),('BYTE_RUN_PAGE:usize=4096','BYTE_RUN_PAGE:usize=65_536')]
edit(R+'🦀️.rs',pairs)
D=R+'📦️document/🦀️.rs'
edit(D,[(' /// 🧵️ Consumes a byte payload run of a borrowed Body; a verified Document replays byte by byte.\n',''' /// 🧵️ Replays up to `maximum` payload bytes of a verified Document into `sink`, one driver action after
 /// another within one call; stops before an action that has to allocate and hands back a token that is
 /// no byte. A Body moves its runs with [`Self::take_byte_run`].
 pub(super) fn replay_bytes<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,range:(usize,usize),maximum:usize,effect:&mut RetainedAllocationEffect<'_>,sink:&mut dyn FnMut(u8)->Result<(),ValueError>)->Result<(usize,Option<Token>),PackRefusal>{
  let Self::Document(owner)=self else{return Ok((0,None))};let Some(driver)=owner.driver_mut()else{return Ok((0,None))};
  let mut count=0;
  for _ in 0..maximum.saturating_mul(8).max(1024){
   if count==maximum||driver.normal_demands()?.capacity_bytes!=0{break}
   match driver.one(source,range,0,effect)?{Some(Token::Byte(byte))=>{sink(byte).map_err(PackRefusal::from)?;count+=1},None=>{},Some(token)=>return Ok((count,Some(token)))}
  }
  Ok((count,None))
 }
 /// 🧵️ Consumes a byte payload run of a borrowed Body; a verified Document replays through [`Self::replay_bytes`].
''')])
