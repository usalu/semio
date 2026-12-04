//! 🔬️ Differential prototype for the retained conformance import observation.

use std::{fs,io::{self,BufRead}};

type Match = (usize,usize,usize);

struct Fuel(usize);

impl Fuel {
    fn spend(&mut self, amount: usize) -> Result<(), ()> {
        self.0=self.0.checked_sub(amount).ok_or(())?;
        Ok(())
    }
}

fn word(byte: u8) -> bool { byte.is_ascii_alphanumeric() || byte==b'_' }

fn whitespace(character: char) -> bool {
    matches!(character,'\u{0009}'..='\u{000D}'|' '| '\u{00A0}'|'\u{1680}'|
        '\u{2000}'..='\u{200A}'|'\u{2028}'|'\u{2029}'|'\u{202F}'|'\u{205F}'|'\u{3000}'|'\u{FEFF}')
}

fn skip_space(text: &str, position: usize, fuel: &mut Fuel) -> Result<usize, ()> {
    let count=text[position..].chars().take_while(|character|whitespace(*character)).map(char::len_utf8).sum();
    fuel.spend(count)?;
    Ok(position+count)
}

fn quoted(text: &str, position: usize, fuel: &mut Fuel) -> Result<Option<Match>, ()> {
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

fn from(text: &str, after: usize, fuel: &mut Fuel) -> Result<Option<Match>, ()> {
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

fn choice(text: &str, position: usize, character: char, fuel: &mut Fuel) -> Result<Option<Match>, ()> {
    let bytes=text.as_bytes();
    let prefix=whitespace(character)||matches!(character,';'|'{'|'}'|'(');
    for start in [ (position==0).then_some(position),prefix.then_some(position+character.len_utf8()) ].into_iter().flatten() {
        if bytes[start..].starts_with(b"import") || bytes[start..].starts_with(b"export") {
            if let Some(found)=from(text,start+6,fuel)? { return Ok(Some(found)); }
        }
    }
    for start in [ (position==0).then_some(position),prefix.then_some(position+character.len_utf8()) ].into_iter().flatten() {
        if bytes[start..].starts_with(b"import") {
            if let Some(found)=quoted(text,skip_space(text,start+6,fuel)?,fuel)? { return Ok(Some(found)); }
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

fn imports(text: &str) -> Result<Vec<&str>, ()> {
    let mut fuel=Fuel(text.len().saturating_mul(16).max(4096));
    let mut imports=Vec::new();
    let mut previous_end=0;
    for (position,character) in text.char_indices() {
        if position<previous_end { continue; }
        fuel.spend(1)?;
        if let Some((start,end,next))=choice(text,position,character,&mut fuel)? {
            imports.push(&text[start..end]);
            previous_end=next;
        }
    }
    imports.sort_unstable_by(|left,right|left.encode_utf16().cmp(right.encode_utf16()));
    imports.dedup();
    Ok(imports)
}

fn main() -> io::Result<()> {
    for line in io::stdin().lock().lines() {
        let path=line?;
        let source=fs::read_to_string(path)?;
        match imports(&source) {
            Ok(imports) => {
                for path in imports {
                    for byte in path.bytes() { print!("{byte:02x}"); }
                    print!(",");
                }
                println!();
            }
            Err(()) => println!("!bound"),
        }
    }
    Ok(())
}
