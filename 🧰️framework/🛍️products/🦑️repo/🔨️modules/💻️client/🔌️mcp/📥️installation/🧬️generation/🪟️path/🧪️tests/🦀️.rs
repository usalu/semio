//! 🧪 Exercises the neutral Windows PATH corpus on every host.

use super::*;

fn equal(left:&[u16],right:&[u16])->bool {
    use std::string::FromUtf16Error;
    let fold = |units:&[u16]| -> Result<String,FromUtf16Error> { Ok(String::from_utf16(units)?.to_lowercase()) };
    fold(left).ok().zip(fold(right).ok()).is_some_and(|(left,right)|left==right)
}

#[test]
fn shared_windows_path_cases_are_exact_and_idempotent() {
    let cases:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let wide=|text:&Value|text.as_str().unwrap_or_default().encode_utf16().collect::<Vec<_>>();
    for case in cases.as_array().unwrap() {
        let root=wide(&case["root"]);
        let directory=wide(&case["directory"]);
        let next=rewrite(&wide(&case["before"]),&root,&directory,equal).unwrap();
        assert_eq!(next,wide(&case["after"]),"{}",case["name"]);
        assert_eq!(rewrite(&next,&root,&directory,equal).unwrap(),next,"{}",case["name"]);
    }
}

#[test]
fn path_bounds_are_checked_in_utf16_and_invalid_values_are_unchanged() {
    let root=r"C:\Semio\repo".encode_utf16().collect::<Vec<_>>();
    let directory=r"C:\Semio\repo\bin".encode_utf16().collect::<Vec<_>>();
    let limit=maximum_units();
    let available=limit-directory.len()-2;
    let old=vec![b'x' as u16;available];
    let next=rewrite(&old,&root,&directory,equal).unwrap();
    assert_eq!(next.len(),limit-1);
    assert!(rewrite(&[old.as_slice(),&[b'x' as u16]].concat(),&root,&directory,equal).is_err());
    assert!(rewrite(&[b'a' as u16,0],&root,&directory,equal).is_err());
    assert!(rewrite(&[],&root,&[SEPARATOR],equal).is_err());
    let preserved=vec![0xd800,b'a' as u16];
    assert!(rewrite(&preserved,&root,&directory,equal).unwrap().ends_with(&preserved));
}
