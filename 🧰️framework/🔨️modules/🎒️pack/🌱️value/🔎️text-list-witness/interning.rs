//! ♻️ Resumable canonical interning proof for an exact borrowed text list.
use super::{BorrowedSymbolTableCursor,SymbolTableItemStep,BorrowedTextListCursor,TextListItemStep,BorrowedTextListItem};

/// ⏱️ The caller must fund each reported unit before advancing.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InterningProofStep { Progress { work:u8 }, Complete }

#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase { Symbols, SymbolScan, SymbolCompare, Items, InlineScan, InlineCompare, Done, Fault }

/// 🧵️ Checks exact symbol usage and long-inline uniqueness without allocating.
pub struct BorrowedTextListInterningProof<'a>{
 source:&'a[u8],list_range:(usize,usize),
 max_items:u64,max_text:u64,phase:Phase,
 symbols:BorrowedSymbolTableCursor<'a>,items:Option<BorrowedTextListCursor<'a>>,scan:Option<BorrowedTextListCursor<'a>>,
 symbol_count:u64,current_index:u64,current:(usize,usize),references:u8,
 other:(usize,usize),offset:usize,left:Option<u8>,
}

impl<'a> BorrowedTextListInterningProof<'a>{
 /// 🎟️ Binds exact, ordered symbol and list ranges to one immutable source.
 pub fn new(source:&'a[u8],symbols:(usize,usize),list:(usize,usize),max_symbols:u64,max_items:u64,max_text:u64)->Result<Self,&'static str>{
  if symbols.0>symbols.1||symbols.1>list.0||list.0>list.1||list.1>source.len(){return Err("interning ranges overlap or escape source");}
  let cursor=BorrowedSymbolTableCursor::new(source,symbols,max_symbols,max_text)?;
  Ok(Self{source,list_range:list,max_items,max_text,phase:Phase::Symbols,symbols:cursor,items:None,scan:None,symbol_count:0,current_index:0,current:(0,0),references:0,other:(0,0),offset:0,left:None})
 }

 fn list(&self)->Result<BorrowedTextListCursor<'a>,&'static str>{
  BorrowedTextListCursor::new(self.source,self.list_range,self.symbol_count,self.max_items,self.max_text)
 }

 fn compare(&mut self)->Option<bool>{
  if self.offset==self.current.1-self.current.0{return Some(true);}
  if let Some(left)=self.left.take(){
   let right=self.source[self.other.0+self.offset];self.offset+=1;
   if left!=right{return Some(false);}
  }else{self.left=Some(self.source[self.current.0+self.offset]);}
  None
 }

 /// 🪜️ Advances one bounded substep; zero work leaves the proof unchanged.
 pub fn advance(&mut self,maximum_work:u64)->Result<InterningProofStep,&'static str>{
  if self.phase==Phase::Fault{return Err("interning proof remains faulted");}
  if maximum_work==0{return Ok(InterningProofStep::Progress{work:0});}
  let result=(||{
   match self.phase{
    Phase::Symbols=>match self.symbols.advance_item(1)?{
     SymbolTableItemStep::Progress{..}=>{},
     SymbolTableItemStep::Item{index,start,end,..}=>{
      self.current_index=index;self.current=(start,end);self.references=0;
      self.symbol_count=self.symbols.count().ok_or("symbol count unavailable")?;
      self.scan=Some(self.list()?);self.phase=Phase::SymbolScan;
     },
     SymbolTableItemStep::Complete=>{
      self.symbol_count=self.symbols.count().ok_or("symbol count unavailable")?;
      self.items=Some(self.list()?);self.phase=Phase::Items;
     },
    },
    Phase::SymbolScan=>match self.scan.as_mut().unwrap().advance_item(1)?{
     TextListItemStep::Progress{..}=>{},
     TextListItemStep::Complete=>{
      let required=if self.current.1-self.current.0<=128{1}else{2};
      if self.references<required{return Err("symbol has noncanonical usage");}
      self.scan=None;self.phase=Phase::Symbols;
     },
     TextListItemStep::Item{item,..}=>match item{
      BorrowedTextListItem::Symbol(index)=>{if index==self.current_index{self.references=self.references.saturating_add(1);}},
      BorrowedTextListItem::Inline{start,end}=>{
       if end-start==self.current.1-self.current.0{
        self.other=(start,end);self.offset=0;self.left=None;self.phase=Phase::SymbolCompare;
       }
      },
     },
    },
    Phase::SymbolCompare=>if let Some(equal)=self.compare(){
     if equal{return Err("inline text duplicates a symbol");}self.phase=Phase::SymbolScan;
    },
    Phase::Items=>match self.items.as_mut().unwrap().advance_item(1)?{
     TextListItemStep::Progress{..}=>{},
     TextListItemStep::Complete=>self.phase=Phase::Done,
     TextListItemStep::Item{item,..}=>if let BorrowedTextListItem::Inline{start,end}=item{
      self.current=(start,end);self.scan=Some(self.list()?);self.phase=Phase::InlineScan;
     },
    },
    Phase::InlineScan=>match self.scan.as_mut().unwrap().advance_item(1)?{
     TextListItemStep::Progress{..}=>{},
     TextListItemStep::Complete=>{self.scan=None;self.phase=Phase::Items;},
     TextListItemStep::Item{item,..}=>if let BorrowedTextListItem::Inline{start,end}=item{
      if start>self.current.0 && end-start==self.current.1-self.current.0{
       self.other=(start,end);self.offset=0;self.left=None;self.phase=Phase::InlineCompare;
      }
     },
    },
    Phase::InlineCompare=>if let Some(equal)=self.compare(){
     if equal{return Err("inline text is repeated");}self.phase=Phase::InlineScan;
    },
    Phase::Done=>return Ok(InterningProofStep::Complete),
    Phase::Fault=>unreachable!(),
   }
   Ok(InterningProofStep::Progress{work:1})
  })();
  if result.is_err(){self.phase=Phase::Fault;}result
 }
}
