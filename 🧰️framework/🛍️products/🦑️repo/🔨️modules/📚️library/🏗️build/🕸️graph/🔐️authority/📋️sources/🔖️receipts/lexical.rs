//! 🔬️ The authored conformance literal grammar, with finite observation work.

use super::{checkpoint, RegistryError, Unavailable};

type Match = (usize,usize,usize);

pub(super) const EXPRESSION_SHA256: &str = "a656aae01589db1d99670a03d98df454a1c1723991f60487e7bba34d1a7b26d1";

struct Fuel<'a> {
    remaining: usize,
    since_checkpoint: usize,
    cancelled: &'a dyn Fn()->bool,
}

impl Fuel<'_> {
    fn spend(&mut self, amount: usize) -> Result<(), RegistryError> {
        self.remaining=self.remaining.checked_sub(amount).ok_or(Unavailable)?;
        self.since_checkpoint+=amount;
        if self.since_checkpoint>=4096 {
            self.since_checkpoint=0;
            checkpoint(self.cancelled)?;
        }
        Ok(())
    }
}

fn word(byte: u8) -> bool { byte.is_ascii_alphanumeric() || byte==b'_' }

fn whitespace(character: char) -> bool {
    matches!(character,'\u{0009}'..='\u{000D}'|' '| '\u{00A0}'|'\u{1680}'|
        '\u{2000}'..='\u{200A}'|'\u{2028}'|'\u{2029}'|'\u{202F}'|'\u{205F}'|'\u{3000}'|'\u{FEFF}')
}

fn skip_space(text: &str, position: usize, fuel: &mut Fuel<'_>) -> Result<usize, RegistryError> {
    let count=text[position..].chars().take_while(|character|whitespace(*character)).map(char::len_utf8).sum();
    fuel.spend(count)?;
    Ok(position+count)
}

fn quoted(text: &str, position: usize, fuel: &mut Fuel<'_>) -> Result<Option<Match>, RegistryError> {
    if !matches!(text.as_bytes().get(position),Some(b'\''|b'"')) { return Ok(None); }
    let start=position+1;
    for (offset,byte) in text.as_bytes()[start..].iter().enumerate() {
        fuel.spend(1)?;
        if matches!(byte,b'\''|b'"') {
            return Ok((offset!=0).then_some((start,start+offset,start+offset+1)));
        }
    }
    Ok(None)
}

fn from(text: &str, after: usize, fuel: &mut Fuel<'_>) -> Result<Option<Match>, RegistryError> {
    let bytes=text.as_bytes();
    if bytes.get(after).copied().is_some_and(word) { return Ok(None); }
    for position in after..bytes.len() {
        fuel.spend(1)?;
        if matches!(bytes[position],b'\''|b'"'|b'`'|b';') { break; }
        if bytes[position..].starts_with(b"from") && !word(bytes[position-1]) {
            if let Some(found)=quoted(text,skip_space(text,position+4,fuel)?,fuel)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}

fn choice(text: &str, position: usize, character: char, fuel: &mut Fuel<'_>) -> Result<Option<Match>, RegistryError> {
    let bytes=text.as_bytes();
    let after=position+character.len_utf8();
    let start=if position==0 && matches!(bytes[0],b'i'|b'e') { Some(0) }
        else if matches!(bytes.get(after),Some(b'i'|b'e')) && (whitespace(character)||matches!(character,';'|'{'|'}'|'(')) { Some(after) }
        else { None };
    if let Some(start)=start {
        let tail=&bytes[start..];
        let importing=tail.starts_with(b"import");
        if importing || tail.starts_with(b"export") {
            if let Some(found)=from(text,start+6,fuel)? { return Ok(Some(found)); }
            if importing {
                if let Some(found)=quoted(text,skip_space(text,start+6,fuel)?,fuel)? { return Ok(Some(found)); }
            }
        }
    }
    if position>0 && word(bytes[position-1]) { return Ok(None); }
    let width=if bytes[position..].starts_with(b"import"){6}else if bytes[position..].starts_with(b"require"){7}else{return Ok(None);};
    let opening=skip_space(text,position+width,fuel)?;
    if bytes.get(opening)!=Some(&b'(') { return Ok(None); }
    let Some((start,end,tail))=quoted(text,skip_space(text,opening+1,fuel)?,fuel)? else {return Ok(None);};
    let closing=skip_space(text,tail,fuel)?;
    Ok((bytes.get(closing)==Some(&b')')).then_some((start,end,closing+1)))
}

pub(super) fn imports<'a>(text: &'a str, minimum: usize, work_per_byte: usize, cancelled: &dyn Fn()->bool) -> Result<Vec<&'a str>, RegistryError> {
    checkpoint(cancelled)?;
    let remaining=text.len().saturating_mul(work_per_byte).max(minimum);
    let mut fuel=Fuel { remaining, since_checkpoint: 0, cancelled };
    let mut imports=Vec::new();
    let mut previous_end=0;
    for (position,character) in text.char_indices() {
        if position<previous_end { continue; }
        fuel.spend(1)?;
        if !matches!(character,'i'|'r') && !(position==0 && character=='e')
            && !matches!(text.as_bytes().get(position+character.len_utf8()),Some(b'i'|b'e')) { continue; }
        if let Some((start,end,next))=choice(text,position,character,&mut fuel)? {
            imports.push(&text[start..end]);
            previous_end=next;
        }
    }
    imports.sort_unstable_by(|left,right|left.encode_utf16().cmp(right.encode_utf16()));
    imports.dedup();
    checkpoint(cancelled)?;
    Ok(imports)
}

