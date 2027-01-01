//! 🔢️ Exact comparison for arbitrary decimal graph integers.
#[path="📜️wire.rs"]
pub(super) mod wire;
#[path="🛫️wire.rs"]
pub(super) mod wire_encode;
#[path="📦️scalar.rs"]
pub(super) mod scalar;
use std::cmp::Ordering;
use std::hash::{Hash,Hasher};

fn parts(text:&str)->Option<(bool,&str)>{
 let (negative,digits)=if let Some(rest)=text.strip_prefix('-'){(true,rest)}else if let Some(rest)=text.strip_prefix('+'){(false,rest)}else{(false,text)};
 if digits.is_empty() || !digits.bytes().all(|byte|byte.is_ascii_digit()){return None}
 let significant=digits.trim_start_matches('0');
 if significant.is_empty(){Some((false,"0"))}else{Some((negative,significant))}
}

/// 🛂️ Validates one original arbitrary-length signed decimal lexeme.
#[must_use]
pub fn valid_integer_lexeme(value:&str)->bool{parts(value).is_some()}

/// 🔍️ Compares signed decimal integer lexemes without narrowing or allocating.
#[must_use]
pub fn compare_integer_lexemes(left:&str,right:&str)->Option<Ordering>{
 let (negative_left,left)=parts(left)?;let (negative_right,right)=parts(right)?;
 if negative_left!=negative_right{return Some(if negative_left{Ordering::Less}else{Ordering::Greater})}
 let magnitude=left.len().cmp(&right.len()).then_with(||left.cmp(right));
 Some(if negative_left{magnitude.reverse()}else{magnitude})
}

/// 🌊️ Compares a decimal integer with the exact represented value of a finite binary float.
#[must_use]
pub fn compare_integer_float(integer:&str,float:f64)->Option<Ordering>{
 if !float.is_finite(){return None}
 let truncated=float.trunc();let as_integer=format!("{truncated:.0}");
 let ordering=compare_integer_lexemes(integer,&as_integer)?;
 if ordering!=Ordering::Equal{return Some(ordering)}
 Some(if float>truncated{Ordering::Less}else if float<truncated{Ordering::Greater}else{Ordering::Equal})
}

/// #️⃣ Hashes exact integer values with a shared domain for equal finite integral floats.
pub fn hash_integer_lexeme<H:Hasher>(integer:&str,state:&mut H)->bool{
 let Some((negative,digits))=parts(integer)else{return false};
 0_u8.hash(state);negative.hash(state);digits.hash(state);true
}

/// 🌊️ Hashes a finite float consistently with equal decimal integer values.
pub fn hash_finite_number<H:Hasher>(value:f64,state:&mut H)->bool{
 if !value.is_finite(){return false}
 if value.fract()==0.0{return hash_integer_lexeme(&format!("{value:.0}"),state)}
 1_u8.hash(state);value.to_bits().hash(state);true
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
