#[cfg(test)]
mod error_ownership_tests {
    use super::*;
    fn row(name:&str)->(&'static str,&'static str) {
        include_str!("__FIXTURE_PATH__").lines().map(|line| {
            let mut fields=line.splitn(3,'|');
            (fields.next().unwrap(),fields.next().unwrap(),fields.next().unwrap())
        }).find_map(|(id,xml,error)|(id==name).then_some((xml,error))).unwrap()
    }
    #[test]
    fn mismatch_preserves_open_frame_and_child() {
        let (source,error)=row("mismatch");
        let mut cursor=XmlDocumentCursor::new(source.into());
        loop { match cursor.advance(1) { Err(e)=>{assert!(e.contains(error));break},Ok(XmlCursorStep::More)=>{},Ok(XmlCursorStep::Complete(_))=>panic!("expected mismatch") } }
        let mut names=Vec::new();let mut text=String::new();
        loop {match cursor.retire_one(1) {
            CursorRetireStep::Record(CursorRetireRecord::ElementName(n))=>names.push(n),
            CursorRetireStep::Record(CursorRetireRecord::Node(XmlNode::Text{text:t}))=>text=t,
            CursorRetireStep::Record(_)=>{},
            CursorRetireStep::Complete=>break,
            CursorRetireStep::Pending=>panic!("grant stalled"),
        }}
        assert_eq!(names,["g","svg"]);assert_eq!(text,"λ");
    }
    #[test]
    fn invalid_boundary_preserves_document_for_retirement() {
        let (source,error)=row("boundary");
        let mut cursor=XmlDocumentCursor::new(source.into());
        cursor.phase=Phase::Epilog;cursor.pos=source.len();
        cursor.prolog.push(XmlNode::Text{text:"x".into()});
        cursor.root=Some(XmlNode::Element{name:"svg".into(),attrs:Vec::new(),children:vec![XmlNode::Text{text:"λ".into()}]});
        assert!(cursor.advance(1).err().unwrap().contains(error));
        let mut root=false;let mut boundary=false;
        loop {match cursor.retire_one(1) {
            CursorRetireStep::Record(CursorRetireRecord::Node(XmlNode::Element{name,children,..}))=>{root=name=="svg" && matches!(children.as_slice(),[XmlNode::Text{text}] if text=="λ");},
            CursorRetireStep::Record(CursorRetireRecord::Node(XmlNode::Text{text}))=>boundary=text=="x",
            CursorRetireStep::Record(_)=>{},
            CursorRetireStep::Complete=>break,
            CursorRetireStep::Pending=>panic!("grant stalled"),
        }}
        assert!(root);assert!(boundary);
    }
}
