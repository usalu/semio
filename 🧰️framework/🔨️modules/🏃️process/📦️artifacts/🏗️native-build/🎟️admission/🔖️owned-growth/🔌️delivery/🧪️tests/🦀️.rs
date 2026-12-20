use super::decode;

#[test]
fn child_selection_requires_exact_frame_and_process() {
    let source = "a".repeat(64);
    let input = "b".repeat(64);
    let body = format!("semio-owned-compiler-v1\t42\t2\t{source}\t{input}\n");
    assert!(decode(body.as_bytes(), 42).is_some());
    for invalid in [
        body.replace("\t42\t", "\t042\t"),
        body.replace("\t42\t", "\t43\t"),
        body.replace("\t2\t", "\t0\t"),
        body.replace("\t2\t", "\t9007199254740992\t"),
        body.replace(&source, &source.to_uppercase()),
        body.trim_end().to_owned(),
        format!("{body}extra"),
        "x".repeat(193),
    ] {
        assert!(decode(invalid.as_bytes(), 42).is_none(), "{invalid:?}");
    }
}

#[test]
fn broker_frame_fixture_rejects_noncanonical_capabilities(){
 let source="a".repeat(64);let input="b".repeat(64);let frame=format!("semio-owned-compiler-v1\t42\t2\t{source}\t{input}\n");
 for row in include_str!("../../📨️delivery/🧪️tests/🔣️.tsv").lines().skip(1){let (name,expected)=row.split_once('\t').unwrap();let value=match name{"exact"=>frame.clone(),"wrong-pid"=>frame.replace("\t42\t","\t43\t"),"zero-pid"=>frame.replace("\t42\t","\t0\t"),"leading-pid"=>frame.replace("\t42\t","\t042\t"),"leading-attempt"=>frame.replace("\t2\t","\t02\t"),"zero-attempt"=>frame.replace("\t2\t","\t0\t"),"large-attempt"=>frame.replace("\t2\t","\t9007199254740992\t"),"uppercase-digest"=>frame.replace(&source,&source.to_uppercase()),"short-digest"=>frame.replace(&source,&source[..63]),"extra-field"=>frame.replace('\n',"\textra\n"),"extra-line"=>format!("{frame}extra"),"no-newline"=>frame.trim_end().to_owned(),"crlf"=>frame.replace('\n',"\r\n"),"oversized"=>"x".repeat(193),_=>panic!("unknown fixture")};assert_eq!(decode(value.as_bytes(),42).is_some(),expected=="true","{name}");}
}
