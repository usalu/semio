import sys,shutil,pathlib
L,S=map(pathlib.Path,sys.argv[1:3])
def edit(rel,pairs):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/rel,p)
    p=S/'b'/rel;t=p.read_text()
    for old,new in pairs:
        assert t.count(old)==1,(rel,old[:80],t.count(old));t=t.replace(old,new)
    p.write_text(t)
R='🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/🫴️receiving/'
edit(R+'🦀️.rs',[
 ('    let (mut taken,mut born,mut spare)=(0,0usize,None);\n','    let (mut taken,mut born,mut spare)=(0,0usize,None);\n    let parsed=self.cursor.allocated_bytes();\n'),
 ('capacity>grant.maximum_capacity_bytes.saturating_sub(born){break}','capacity>grant.maximum_capacity_bytes.saturating_sub(born+(self.cursor.allocated_bytes()-parsed)){break}'),
 ('}else{let (count,token)=self.cursor.replay_bytes(source,self.range,page,effect,&mut |byte|bytes.push_reserved_byte(byte)).map_err(pack)?;spare=token;count};',
  '}else{let room=grant.maximum_capacity_bytes.saturating_sub(born+(self.cursor.allocated_bytes()-parsed));let (count,token)=self.cursor.replay_bytes(source,self.range,page,room,effect,&mut |byte|bytes.push_reserved_byte(byte)).map_err(pack)?;spare=token;count};'),
 ('    if born>0{self.add_capacity(0,born)?;}\n    if spare.is_some()','    let grown=self.cursor.allocated_bytes();self.add_capacity(parsed,grown)?;\n    if born>0{self.add_capacity(0,born)?;}\n    born+=grown-parsed;\n    if spare.is_some()'),
 ('}else{self.cursor.replay_bytes(source,self.range,limit,effect,&mut |byte|{bytes.push(byte);Ok(())}).map_err(pack)?};\n    if spare.is_some(){self.pending=spare;}',
  '}else{let parsed=self.cursor.allocated_bytes();let replayed=self.cursor.replay_bytes(source,self.range,limit,grant.maximum_capacity_bytes,effect,&mut |byte|{bytes.push(byte);Ok(())}).map_err(pack)?;let grown=self.cursor.allocated_bytes();self.add_capacity(parsed,grown)?;replayed};\n    if spare.is_some(){self.pending=spare;}'),
])
edit(R+'📦️document/🦀️.rs',[
 (''' /// 🧵️ Replays up to `maximum` payload bytes of a verified Document into `sink`, one driver action after
 /// another within one call; stops before an action that has to allocate and hands back a token that is
 /// no byte. A Body moves its runs with [`Self::take_byte_run`].''',''' /// 🧵️ Replays up to `maximum` payload bytes of a verified Document into `sink`, one driver action after
 /// another within one call, allocating what the next chunk needs while `capacity` lasts, and hands back a
 /// token that is no byte. The caller accounts the growth of [`Self::allocated_bytes`]. A Body moves its
 /// runs with [`Self::take_byte_run`].'''),
 ('maximum:usize,effect:&mut RetainedAllocationEffect<\'_>,sink:&mut dyn FnMut(u8)->Result<(),ValueError>)->Result<(usize,Option<Token>),PackRefusal>{','maximum:usize,capacity:usize,effect:&mut RetainedAllocationEffect<\'_>,sink:&mut dyn FnMut(u8)->Result<(),ValueError>)->Result<(usize,Option<Token>),PackRefusal>{'),
 ('  let mut count=0;\n  for _ in 0..maximum.saturating_mul(8).max(1024){\n   if count==maximum||driver.normal_demands()?.capacity_bytes!=0{break}\n   match driver.one(source,range,0,effect)?{Some(Token::Byte(byte))=>{sink(byte).map_err(PackRefusal::from)?;count+=1},None=>{},Some(token)=>return Ok((count,Some(token)))}\n  }\n',
  '  let (mut count,mut room)=(0,capacity);\n  for _ in 0..maximum.saturating_mul(8).max(1024){\n   if count==maximum{break}\n   let needed=driver.normal_demands()?.capacity_bytes;if needed>room{break}\n   let before=driver.allocated_bytes();let token=driver.one(source,range,needed,effect)?;room=room.saturating_sub(driver.allocated_bytes().saturating_sub(before));\n   match token{Some(Token::Byte(byte))=>{sink(byte).map_err(PackRefusal::from)?;count+=1},None=>{},Some(token)=>return Ok((count,Some(token)))}\n  }\n'),
])
