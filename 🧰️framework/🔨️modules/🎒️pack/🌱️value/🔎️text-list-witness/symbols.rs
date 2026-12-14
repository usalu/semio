//! 🔤️ Incremental local canonical symbol-table witness.

/// 📊️ A step reports its bounded work separately from bytes consumed.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SymbolTableStep { Progress { work:u8, consumed:usize }, Complete }

/// 🔤️ A bounded step may expose one validated symbol's exact source range.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SymbolTableItemStep { Progress { work:u8, consumed:usize }, Item { work:u8, consumed:usize, index:u64, start:usize, end:usize }, Complete }

#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase { Count, Length, Bytes, Compare, Done, Fault }

/// 🧵️ Borrows one exact table; enclosing code must prove symbol use and schema binding.
pub struct BorrowedSymbolTableCursor<'a> {
    source:&'a [u8], end:usize, position:usize, max_symbols:u64, max_bytes:u64,
    phase:Phase, remaining:u64, count:Option<u64>, exact:bool, value:u64, shift:u32, digits:u8,
    start:usize, stop:usize, previous:Option<(usize,usize)>, offset:usize, left:Option<u8>,
    utf8:[u8;4], utf8_len:u8, utf8_need:u8, completed:Option<(u64,usize,usize)>,

}

impl<'a> BorrowedSymbolTableCursor<'a> {
    /// 🎟️ Binds an immutable source and exact table range without allocation.
    pub fn new(source:&'a [u8],range:(usize,usize),max_symbols:u64,max_bytes:u64)->Result<Self,&'static str>{
        if range.0>range.1 || range.1>source.len(){return Err("symbol range escaped its source");}
        Ok(Self{source,end:range.1,position:range.0,max_symbols,max_bytes,phase:Phase::Count,remaining:0,count:None,exact:true,value:0,shift:0,digits:0,start:0,stop:0,previous:None,offset:0,left:None,utf8:[0;4],utf8_len:0,utf8_need:0,completed:None})
    }

    /// 🧭️ Binds a bounded prefix whose end will be discovered from its own count.
    pub fn new_prefix(source:&'a [u8],range:(usize,usize),max_symbols:u64,max_bytes:u64)->Result<Self,&'static str>{
        let mut cursor=Self::new(source,range,max_symbols,max_bytes)?;cursor.exact=false;Ok(cursor)
    }

    /// 🔢️ Returns the validated table count once its prefix has been read.
    pub fn count(&self)->Option<u64>{self.count}

    /// 📍️ Returns the consumed source position.
    pub fn position(&self)->usize{self.position}

    fn byte(&mut self)->Result<u8,&'static str>{
        if self.position>=self.end{return Err("symbol table truncated");}
        let b=self.source[self.position];self.position+=1;Ok(b)
    }

    fn number(&mut self,b:u8)->Result<Option<u64>,&'static str>{
        let part=u64::from(b&127);
        if self.digits==9 && (b&128!=0 || part>1){return Err("symbol varint overflow");}
        self.value|=part<<self.shift;self.digits+=1;
        if b&128!=0 {self.shift+=7;return Ok(None);}
        if self.digits>1 && part==0{return Err("symbol varint is not minimal");}
        let value=self.value;self.value=0;self.shift=0;self.digits=0;Ok(Some(value))
    }

    fn utf8_byte(&mut self,b:u8)->Result<(),&'static str>{
        if self.utf8_need==0 {
            self.utf8_len=0;
            self.utf8_need=match b {0..=0x7f=>1,0xc2..=0xdf=>2,0xe0..=0xef=>3,0xf0..=0xf4=>4,_=>return Err("invalid symbol UTF-8")};
        } else if b&0xc0!=0x80{return Err("invalid symbol UTF-8");}
        self.utf8[self.utf8_len as usize]=b;self.utf8_len+=1;
        if self.utf8_len==self.utf8_need {
            std::str::from_utf8(&self.utf8[..self.utf8_len as usize]).map_err(|_|"invalid symbol UTF-8")?;
            self.utf8_len=0;self.utf8_need=0;
        }
        Ok(())
    }

    fn accept(&mut self){
        self.completed=Some((self.count.unwrap()-self.remaining,self.start,self.stop));self.previous=Some((self.start,self.stop));self.remaining-=1;self.offset=0;self.left=None;
        self.phase=if self.remaining==0 {Phase::Done}else{Phase::Length};
    }

    fn finish_symbol(&mut self)->Result<(),&'static str>{
        if self.utf8_need!=0{return Err("symbol ends inside UTF-8");}
        if self.previous.is_some(){self.phase=Phase::Compare;}else{self.accept();}
        Ok(())
    }

    /// ⏱️ Performs at most one byte read or bounded transition; zero work leaves state unchanged.
    pub fn advance(&mut self,maximum_work:u64)->Result<SymbolTableStep,&'static str>{
        if self.phase==Phase::Fault{return Err("symbol witness remains faulted");}
        if maximum_work==0{return Ok(SymbolTableStep::Progress{work:0,consumed:0});}
        self.completed=None;
        let before=self.position;
        let result=(||{
            match self.phase {
                Phase::Done=>{if self.exact && self.position!=self.end{return Err("symbol table has trailing bytes");}return Ok(SymbolTableStep::Complete);},
                Phase::Count=>{let b=self.byte()?;if let Some(n)=self.number(b)? {
                    if n>self.max_symbols{return Err("symbol count exceeds grant");}
                    self.count=Some(n);self.remaining=n;self.phase=if n==0{Phase::Done}else{Phase::Length};
                }},
                Phase::Length=>{let b=self.byte()?;if let Some(n)=self.number(b)? {
                    if n>self.max_bytes{return Err("symbol length exceeds grant");}
                    let n=usize::try_from(n).map_err(|_|"symbol length exceeds platform")?;
                    self.start=self.position;self.stop=self.position.checked_add(n).ok_or("symbol length overflow")?;
                    if self.stop>self.end{return Err("symbol table truncated");}
                    if n==0{self.finish_symbol()?;}else{self.phase=Phase::Bytes;}
                }},
                Phase::Bytes=>{let b=self.byte()?;self.utf8_byte(b)?;if self.position==self.stop{self.finish_symbol()?;}},
                Phase::Compare=>{
                    let (start,stop)=self.previous.unwrap();
                    let previous_len=stop-start;let current_len=self.stop-self.start;
                    if self.offset==previous_len.min(current_len) {
                        if previous_len>=current_len{return Err("symbols are not strictly ordered");}
                        self.accept();
                    } else if let Some(left)=self.left.take(){
                        let right=self.source[self.start+self.offset];
                        if left>right{return Err("symbols are not strictly ordered");}
                        if left<right{self.accept();}else{self.offset+=1;}
                    } else {self.left=Some(self.source[start+self.offset]);}
                },
                Phase::Fault=>unreachable!(),
            }
            Ok(SymbolTableStep::Progress{work:1,consumed:self.position-before})
        })();
        if result.is_err(){self.phase=Phase::Fault;}
        result
    }

    /// 📥️ Returns each validated symbol in the step which completes its ordering proof.
    pub fn advance_item(&mut self,maximum_work:u64)->Result<SymbolTableItemStep,&'static str>{
        match self.advance(maximum_work)?{
            SymbolTableStep::Complete=>Ok(SymbolTableItemStep::Complete),
            SymbolTableStep::Progress{work,consumed}=>match if maximum_work==0{None}else{self.completed.take()}{
                Some((index,start,end))=>Ok(SymbolTableItemStep::Item{work,consumed,index,start,end}),
                None=>Ok(SymbolTableItemStep::Progress{work,consumed}),
            }
        }
    }
}
