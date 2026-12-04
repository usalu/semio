//! 🪟️ Prepares the stable repository directory for the Windows user PATH.

use std::{io,sync::LazyLock};
use serde_json::Value;

#[cfg(windows)]
#[path = "🗃️registry/🦀️.rs"]
mod registry;
#[cfg(windows)]
pub(super) use registry::{persist,validate};
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("authored Windows PATH policy")["definitions"]["Protocol"]["const"].clone());
const BACKSLASH: u16 = b'\\' as u16;
const SEPARATOR: u16 = b';' as u16;

fn normalized_spelling(path: &[u16]) -> Vec<u16> {
    let path:Vec<_>=path.iter().map(|&unit|if unit==b'/' as u16 {BACKSLASH}else{unit}).collect();
    const EXTENDED: &[u16] = &[BACKSLASH,BACKSLASH,b'?' as u16,BACKSLASH];
    const UNC: &[u16] = &[b'U' as u16,b'N' as u16,b'C' as u16,BACKSLASH];
    if let Some(suffix)=path.strip_prefix(EXTENDED) {
        if suffix.get(..UNC.len()).is_some_and(|head|head.iter().zip(UNC).all(|(&left,&right)|u8::try_from(left).is_ok_and(|byte|byte.eq_ignore_ascii_case(&(right as u8))))) {
            return [BACKSLASH,BACKSLASH].into_iter().chain(suffix[UNC.len()..].iter().copied()).collect();
        }
        if suffix.get(1)==Some(&(b':' as u16)) { return suffix.to_vec(); }
    }
    path
}

fn normalized(path: &[u16]) -> Vec<u16> {
    let mut path = normalized_spelling(path);
    path.truncate(path.iter().rposition(|unit| *unit != BACKSLASH).map_or(0, |at| at + 1));
    path
}

#[cfg(windows)]
pub(super) fn same_executable(left: &std::path::Path, right: &std::path::Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let spelling = |path: &std::path::Path| normalized_spelling(&path.as_os_str().encode_wide().collect::<Vec<_>>());
    registry::same(&spelling(left), &spelling(right))
}

fn generation(path: &[u16], root: &[u16], same: &impl Fn(&[u16], &[u16])->bool) -> bool {
    let Some(at)=path.iter().rposition(|unit|*unit==BACKSLASH) else { return false; };
    let digest=&path[at+1..];
    digest.len()==64&&digest.iter().all(|&unit|u8::try_from(unit).is_ok_and(|byte|matches!(byte,b'0'..=b'9'|b'a'..=b'f')))
        && same(&path[..at],root)
}

fn maximum_units() -> usize { POLICY["maximumValueUnits"].as_u64().expect("authored PATH bound") as usize }

fn rewrite(before: &[u16], root: &[u16], directory: &[u16], same: impl Fn(&[u16], &[u16])->bool) -> io::Result<Vec<u16>> {
    if before.len()>=maximum_units()||before.contains(&0)||directory.is_empty()
        || root.iter().chain(directory).any(|unit|*unit<32||*unit==SEPARATOR) {
        return Err(io::Error::other("Bounded Windows user PATH required / Gültiger Windows Benutzer-PATH erforderlich"));
    }
    let root=normalized(root);
    let managed=normalized(directory);
    let mut result=managed.clone();
    if !before.is_empty() {
        for entry in before.split(|unit|*unit==SEPARATOR) {
            let path=normalized(entry);
            if same(&path,&managed)||generation(&path,&root,&same) { continue; }
            result.push(SEPARATOR);
            result.extend_from_slice(entry);
        }
    }
    if result.len()>=maximum_units() {
        return Err(io::Error::other("Windows user PATH exceeds its bound / Windows Benutzer-PATH ist zu lang"));
    }
    Ok(result)
}
