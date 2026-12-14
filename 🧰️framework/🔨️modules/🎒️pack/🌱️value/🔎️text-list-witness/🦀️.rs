//! 🔎️ Bounded borrowed local checks for one canonical list-of-text field.
//! 🧭️ Completion does not prove the enclosing symbol table, schema, or cross-item interning.
use semio_framework_pack_record_schema::{TAG_LIST, TAG_STR, TAG_STR_INLINE};

mod symbols;
pub use symbols::{BorrowedSymbolTableCursor,SymbolTableStep,SymbolTableItemStep};
mod interning;
pub use interning::{BorrowedTextListInterningProof,InterningProofStep};

/// 📊️ One step consumes at most one source byte; the caller funds each step.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TextListStep { Progress { consumed:usize }, Complete }

/// 🔤️ A validated item refers to the same immutable source or to its symbol table.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BorrowedTextListItem { Symbol(u64), Inline { start:usize, end:usize } }

/// 🪜️ One bounded list step optionally returns the item completed by that step.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TextListItemStep { Progress { consumed:usize }, Item { consumed:usize, item:BorrowedTextListItem }, Complete }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Phase { Tag, Count, Item, Symbol, Length, Bytes, Done, Fault }

/// 🧵️ Borrows one exact range; the enclosing owner must separately validate its schema, symbol table and cross-item interning.
pub struct BorrowedTextListCursor<'a> {
    source:&'a [u8], end:usize, position:usize, symbols:u64, maximum_items:u64, maximum_text_bytes:u64,
    phase:Phase, remaining:u64, text_remaining:u64, varint:u64, shift:u32, varint_bytes:u8,
    utf8:[u8;4], utf8_len:u8, utf8_need:u8, text_start:usize, completed:Option<BorrowedTextListItem>,
}

impl<'a> BorrowedTextListCursor<'a> {
    /// 🎟️ Binds the original immutable bytes and exact list range without allocating.
    pub fn new(source:&'a [u8],range:(usize,usize),symbols:u64,maximum_items:u64,maximum_text_bytes:u64)->Result<Self,&'static str>{
        if range.0>range.1 || range.1>source.len(){return Err("text list range escaped its source");}
        Ok(Self{source,end:range.1,position:range.0,symbols,maximum_items,maximum_text_bytes,phase:Phase::Tag,remaining:0,text_remaining:0,varint:0,shift:0,varint_bytes:0,utf8:[0;4],utf8_len:0,utf8_need:0,text_start:0,completed:None})
    }

    /// 📍️ Borrows the current source offset for an enclosing exact record owner.
    pub fn position(&self)->usize {self.position}

    fn byte(&mut self)->Result<u8,&'static str>{
        if self.position>=self.end{return Err("text list was truncated");}
        let byte=self.source[self.position];self.position+=1;Ok(byte)
    }

    fn number(&mut self,byte:u8)->Result<Option<u64>,&'static str>{
        let part=u64::from(byte&127);
        if self.varint_bytes==9 && (byte&128!=0 || part>1){return Err("text list varint overflow");}
        self.varint|=part<<self.shift;self.varint_bytes+=1;
        if byte&128!=0 {self.shift+=7;return Ok(None);}
        if self.varint_bytes>1 && part==0{return Err("text list varint is not minimal");}
        let value=self.varint;self.varint=0;self.shift=0;self.varint_bytes=0;Ok(Some(value))
    }

    fn next_item(&mut self,item:BorrowedTextListItem){
        self.completed=Some(item);self.remaining-=1;self.phase=if self.remaining==0 {Phase::Done}else{Phase::Item};
    }

    fn text_byte(&mut self,byte:u8)->Result<(),&'static str>{
        if self.utf8_need==0 {
            self.utf8_len=0;
            self.utf8_need=match byte {0x00..=0x7f=>1,0xc2..=0xdf=>2,0xe0..=0xef=>3,0xf0..=0xf4=>4,_=>return Err("text list contains invalid UTF-8")};
        } else if byte&0xc0!=0x80 {return Err("text list contains invalid UTF-8");}
        self.utf8[self.utf8_len as usize]=byte;self.utf8_len+=1;
        if self.utf8_len==self.utf8_need {
            std::str::from_utf8(&self.utf8[..self.utf8_len as usize]).map_err(|_|"text list contains invalid UTF-8")?;
            self.utf8_len=0;self.utf8_need=0;
        }
        Ok(())
    }

    /// ⏱️ Advances at most one byte; zero work leaves the cursor unchanged.
    pub fn advance(&mut self,maximum_work:u64)->Result<TextListStep,&'static str>{
        if self.phase==Phase::Fault{return Err("text list witness remains faulted");}
        if self.phase==Phase::Done {
            if self.position==self.end{return Ok(TextListStep::Complete);}
            self.phase=Phase::Fault;return Err("text list has trailing bytes");
        }
        if maximum_work==0{return Ok(TextListStep::Progress{consumed:0});}
        self.completed=None;
        let result=(||{
            let byte=self.byte()?;
            match self.phase {
                Phase::Tag=>{if byte!=TAG_LIST{return Err("text list tag changed");}self.phase=Phase::Count;},
                Phase::Count=>if let Some(count)=self.number(byte)? {if count>self.maximum_items{return Err("text list exceeds item grant");}self.remaining=count;self.phase=if count==0 {Phase::Done}else{Phase::Item};},
                Phase::Item=>{self.phase=match byte {TAG_STR=>Phase::Symbol,TAG_STR_INLINE=>Phase::Length,_=>return Err("text list item is not text")};},
                Phase::Symbol=>if let Some(index)=self.number(byte)? {if index>=self.symbols{return Err("text list symbol is out of range");}self.next_item(BorrowedTextListItem::Symbol(index));},
                Phase::Length=>if let Some(length)=self.number(byte)? {
                    if length<=128 || length>self.maximum_text_bytes{return Err("text list inline text is not canonical or exceeds grant");}
                    self.text_remaining=length;self.text_start=self.position;self.phase=Phase::Bytes;
                },
                Phase::Bytes=>{self.text_byte(byte)?;self.text_remaining-=1;if self.text_remaining==0 {if self.utf8_need!=0{return Err("text list ends inside UTF-8");}self.next_item(BorrowedTextListItem::Inline{start:self.text_start,end:self.position});}},
                Phase::Done|Phase::Fault=>unreachable!(),
            }
            Ok(TextListStep::Progress{consumed:1})
        })();
        if result.is_err(){self.phase=Phase::Fault;}
        result
    }
    /// 📥️ Returns each completed item in the same step; zero work preserves state.
    pub fn advance_item(&mut self,maximum_work:u64)->Result<TextListItemStep,&'static str>{
        match self.advance(maximum_work)?{
            TextListStep::Complete=>Ok(TextListItemStep::Complete),
            TextListStep::Progress{consumed}=>match if maximum_work==0{None}else{self.completed.take()}{
                Some(item)=>Ok(TextListItemStep::Item{consumed,item}),
                None=>Ok(TextListItemStep::Progress{consumed}),
            }
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
