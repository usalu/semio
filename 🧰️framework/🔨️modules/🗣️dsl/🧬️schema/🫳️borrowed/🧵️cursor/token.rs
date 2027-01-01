//! 🔤 Incremental canonical text token emission over an immutable borrowed string.
use super::*;
use semio_framework_value::RetainedCloneProgress;
use semio_framework_dsl_record_emission::native_encoding::{IndexedText, IndexedTextIdentity};
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Scan,Open,Body,Close,Done,Closed}
/// 🧵️ Retains text validation and byte frontier without an owned text copy.
pub struct BorrowedTextToken {
    phase: Phase,
    identity: Option<(usize, usize)>,
    indexed_identity: Option<IndexedTextIdentity>,
    utf8: [u8; 4],
    utf8_len: usize,
    scalar: Option<char>,
    offset: usize,
    unit_offset: usize,
    quoted: bool,
    written: usize,
}
/// 🧾️ Carries the bytes initialized in a single turn.
#[derive(Default,Debug)]
pub struct BorrowedTextTokenProgress{pub written_bytes:usize,pub complete:bool}
/// ⚠️ Preserves the original refusal, initialized prefix and settlement refusal.
#[derive(Debug)]
pub struct BorrowedTextTokenFailure{pub reason:ValueError,pub written_bytes:usize,pub settlement:Option<ValueError>}
impl BorrowedTextToken{
    /// 🌱️ Starts a token; intrinsic strings require quotation.
    pub fn new(force_quote:bool)->Self{Self{phase:if force_quote{Phase::Open}else{Phase::Scan},identity:None,indexed_identity:None,utf8:[0;4],utf8_len:0,scalar:None,offset:0,unit_offset:0,quoted:force_quote,written:0}}
    /// 📍️ Reports the cumulative initialized output.
    pub fn emitted_bytes(&self)->usize{self.written}
    /// 📏️ Quotes the next output span without visiting the source.
    pub fn next_output_byte_demand(&self)->usize{usize::from(match self.phase{Phase::Open|Phase::Close=>self.quoted,Phase::Body=>self.scalar.is_some()||self.identity.is_some_and(|(_,length)|self.offset<length),_=>false})}
    /// ✅️ Reports completion after the final output byte.
    pub fn is_complete(&self)->bool{self.phase==Phase::Done}
    /// 🍂️ Reports retirement of the inline cursor state.
    pub fn terminal_is_empty(&self)->bool{self.phase==Phase::Closed}
    fn failure(reason:ValueError,written_bytes:usize,settlement:Option<ValueError>)->BorrowedTextTokenFailure{BorrowedTextTokenFailure{reason,written_bytes,settlement}}
    fn word_byte(ch:char,quoted:bool,index:usize)->(u8,usize){
        if quoted{
            let escape=match ch{'\\'=>Some(b'\\'),'"'=>Some(b'"'),'\n'=>Some(b'n'),'\r'=>Some(b'r'),'\t'=>Some(b't'),_=>None};
            if let Some(escape)=escape{return(if index==0{b'\\'}else{escape},2)}
            let n=ch as usize;
            if n<32{const HEX:&[u8]=b"0123456789abcdef";let length=if n>=16{6}else{5};let byte=match index{0=>b'\\',1=>b'u',2=>b'{',3=>if n>=16{HEX[n>>4]}else{HEX[n]},4=>if n>=16{HEX[n&15]}else{b'}'},_=>b'}'};return(byte,length)}
        }
        let value=ch as u32;
        if value<0x80{return(value as u8,1)}
        if value<0x800{return(if index==0{0xc0|(value>>6) as u8}else{0x80|(value as u8&0x3f)},2)}
        if value<0x10000{return(match index{0=>0xe0|(value>>12) as u8,1=>0x80|((value>>6) as u8&0x3f),_=>0x80|(value as u8&0x3f)},3)}
        (match index{0=>0xf0|(value>>18) as u8,1=>0x80|((value>>12) as u8&0x3f),2=>0x80|((value>>6) as u8&0x3f),_=>0x80|(value as u8&0x3f)},4)
    }
    /// 🎟️ Performs one externally quoted transition and marks each actual effect.
    pub fn advance_effect(&mut self,text:&str,output:&mut[u8],performed:&mut bool,receipt:&mut RetainedCloneProgress)->Result<BorrowedTextTokenProgress,ValueError>{
        if self.phase==Phase::Closed{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed text token is closed"))}
        if self.is_complete(){return Ok(BorrowedTextTokenProgress{complete:true,..Default::default()})}
        let identity=(text.as_ptr() as usize,text.len());
        if self.indexed_identity.is_some()||self.identity.is_some_and(|old|old!=identity){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed text token source changed"))}
        if self.next_output_byte_demand()!=0&&output.is_empty(){return Ok(Default::default())}
        let mut byte=None;let mut next_phase=self.phase;let mut next_offset=self.offset;let mut next_unit=self.unit_offset;let mut quoted=self.quoted;
        match self.phase{
            Phase::Scan=>{
                if self.offset==0&&!bare_ident_prefix(text){quoted=true;next_phase=Phase::Open}
                else if let Some(ch)=text[self.offset..].chars().next(){
                    let next=text[self.offset+ch.len_utf8()..].chars().next();
                    let valid=if self.offset==0{ch.is_alphabetic()||ch=='_'}else{(ch.is_alphanumeric()||matches!(ch,'_'|'-'|'.'|'/'))&&!(ch=='-'&&next.is_some_and(|value|matches!(value,'>'|'-')))};
                    if valid{next_offset+=ch.len_utf8()}else{next_offset=0;quoted=true;next_phase=Phase::Open}
                }else{quoted=self.offset==0;next_offset=0;next_phase=Phase::Open}
            },
            Phase::Open=>{if quoted{byte=Some(b'"')}next_phase=Phase::Body},
            Phase::Body=>{if let Some(ch)=text[self.offset..].chars().next(){let(value,length)=Self::word_byte(ch,quoted,self.unit_offset);byte=Some(value);next_unit+=1;if next_unit==length{next_unit=0;next_offset+=ch.len_utf8()}}else{next_phase=Phase::Close}},
            Phase::Close=>{if quoted{byte=Some(b'"')}next_phase=Phase::Done},
            Phase::Done|Phase::Closed=>unreachable!(),
        }
        let next_written=self.written.checked_add(usize::from(byte.is_some())).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"borrowed text output length overflow"))?;
        if let Some(byte)=byte{output[0]=byte}
        self.identity=Some(identity);self.offset=next_offset;self.unit_offset=next_unit;self.quoted=quoted;self.phase=next_phase;self.written=next_written;
        *receipt=RetainedCloneProgress{copied_bytes:usize::from(byte.is_some()),..Default::default()};*performed=true;
        Ok(BorrowedTextTokenProgress{written_bytes:usize::from(byte.is_some()),complete:self.is_complete()})
    }
    /// ⏱️ Performs one transition using the actual borrowed encoder work loan.
    pub fn advance(&mut self,text:&str,output:&mut[u8],control:&mut NativeEncodeControl<'_>)->Result<BorrowedTextTokenProgress,BorrowedTextTokenFailure>{
        if self.is_complete(){return Ok(BorrowedTextTokenProgress{complete:true,..Default::default()})}
        if self.terminal_is_empty(){return Err(Self::failure(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed text token is closed"),0,None))}
        if self.indexed_identity.is_some()||self.identity.is_some_and(|old|old!=(text.as_ptr() as usize,text.len())){return Err(Self::failure(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed text token source changed"),0,None))}
        if self.next_output_byte_demand()!=0&&output.is_empty(){return Ok(Default::default())}
        control.checkpoint().map_err(|error|Self::failure(error,0,None))?;
        if !control.prepare_work(1).map_err(|error|Self::failure(error,0,None))?{return Ok(Default::default())}
        let mut performed=false;let mut receipt=RetainedCloneProgress::default();let result=self.advance_effect(text,output,&mut performed,&mut receipt);
        let settlement=if performed{control.commit_work(1)}else{control.cancel_work()};
        match result{Ok(progress)=>{settlement.map_err(|error|Self::failure(error,progress.written_bytes,None))?;Ok(progress)},Err(reason)=>Err(Self::failure(reason,receipt.copied_bytes,settlement.err()))}
    }
    /// 📇️ Emits one funded read or write from a sealed, quoted indexed text source.
    pub fn advance_indexed(&mut self, text: IndexedText<'_>, output: &mut [u8], control: &mut NativeEncodeControl<'_>) -> Result<BorrowedTextTokenProgress, BorrowedTextTokenFailure> {
        if self.is_complete() {
            return Ok(BorrowedTextTokenProgress { complete: true, ..Default::default() });
        }
        let identity = text.identity();
        if !self.quoted || self.terminal_is_empty() || self.identity.is_some() || self.indexed_identity.is_some_and(|old| old != identity) {
            return Err(Self::failure(ValueError::literal(ValueRefusalKind::InvariantViolated, "indexed borrowed text token is closed, unquoted, or its source changed"), 0, None));
        }
        if self.next_output_byte_demand() != 0 && output.is_empty() {
            return Ok(Default::default());
        }
        control.checkpoint().map_err(|error| Self::failure(error, 0, None))?;
        if !control.prepare_work(1).map_err(|error| Self::failure(error, 0, None))? {
            return Ok(Default::default());
        }
        self.indexed_identity = Some(identity);
        let turn = self.indexed_step(text, output);
        let settlement = control.commit_work(1);
        match turn {
            Ok(progress) => {
                settlement.map_err(|error| Self::failure(error, progress.written_bytes, None))?;
                Ok(progress)
            }
            Err(error) => Err(Self::failure(error, 0, settlement.err())),
        }
    }

    fn indexed_step(&mut self, text: IndexedText<'_>, output: &mut [u8]) -> Result<BorrowedTextTokenProgress, ValueError> {
        let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "indexed borrowed text is missing a byte or contains invalid UTF-8");
        let byte = match self.phase {
            Phase::Open => {
                self.phase = Phase::Body;
                Some(b'"')
            }
            Phase::Body => {
                if let Some(ch) = self.scalar {
                    let (byte, width) = Self::word_byte(ch, true, self.unit_offset);
                    self.unit_offset += 1;
                    if self.unit_offset == width {
                        self.unit_offset = 0;
                        self.scalar = None;
                        self.utf8_len = 0;
                    }
                    Some(byte)
                } else if self.offset == text.len() {
                    if self.utf8_len != 0 {
                        return Err(invalid());
                    }
                    self.phase = Phase::Close;
                    None
                } else {
                    let byte = text.byte_at(self.offset)?.ok_or_else(invalid)?;
                    let slot = self.utf8.get_mut(self.utf8_len).ok_or_else(invalid)?;
                    *slot = byte;
                    self.utf8_len += 1;
                    self.offset += 1;
                    match std::str::from_utf8(&self.utf8[..self.utf8_len]) {
                        Ok(scalar) => self.scalar = scalar.chars().next(),
                        Err(error) if error.error_len().is_none() && self.utf8_len < self.utf8.len() => {}
                        Err(_) => return Err(invalid()),
                    }
                    None
                }
            }
            Phase::Close => {
                self.phase = Phase::Done;
                Some(b'"')
            }
            Phase::Scan | Phase::Done | Phase::Closed => unreachable!(),
        };
        let written_bytes = usize::from(byte.is_some());
        if let Some(byte) = byte {
            self.written = self.written.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "borrowed text output length overflow"))?;
            output[0] = byte;
        }
        Ok(BorrowedTextTokenProgress { written_bytes, complete: self.is_complete() })
    }

    /// 🍂️ Retires inline state through a caller-owned effect marker.
    pub fn close_effect(&mut self,performed:&mut bool,receipt:&mut RetainedCloneProgress)->Result<bool,ValueError>{
        if self.terminal_is_empty(){return Ok(true)}
        self.phase=Phase::Closed;self.identity=None;self.indexed_identity=None;self.scalar=None;self.utf8_len=0;self.offset=0;self.unit_offset=0;
        *receipt=RetainedCloneProgress::default();*performed=true;Ok(true)
    }
    /// 🍂️ Retires inline state under the actual caller work loan.
    pub fn close(&mut self,control:&mut NativeEncodeControl<'_>)->Result<bool,ValueError>{
        if self.terminal_is_empty(){return Ok(true)}control.checkpoint()?;if !control.prepare_work(1)?{return Ok(false)}
        let mut performed=false;let mut receipt=RetainedCloneProgress::default();let result=self.close_effect(&mut performed,&mut receipt);
        if performed{control.commit_work(1)?}else{control.cancel_work()?}result
    }
}

#[cfg(test)]
#[path="🧪️tests/token.rs"]
mod tests;
