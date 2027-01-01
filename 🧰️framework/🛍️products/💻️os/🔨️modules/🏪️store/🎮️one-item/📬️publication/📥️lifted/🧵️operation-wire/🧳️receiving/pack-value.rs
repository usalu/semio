//! 🎒️ Pack Value bodies and documents borrow the mutation's ordered intrinsic fields.
use semio_framework_dsl_record::native_encoding::{FieldProjectionSource,FieldProjectionView as View,projection_path_error};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node,ArtifactCanonicalJsonText as Text,ArtifactCanonicalJsonTree};
use semio_framework_value::{Number,ValueError,ValueRefusalKind};

#[repr(transparent)]
struct PackValue<M,const RECORD:bool,const TAGGED_KEY:bool=false>(M);

pub(super) fn source<M:ArtifactCanonicalJsonTree,const RECORD:bool>(value:&M)->&dyn FieldProjectionSource{
    unsafe{&*(std::ptr::from_ref(value).cast::<PackValue<M,RECORD>>())}
}

pub(super) fn tagged_key<M:ArtifactCanonicalJsonTree>(value:&M,tag:impl FnOnce(&str)->Option<u64>)->Option<(u64,&dyn FieldProjectionSource)>{
    if !matches!(value.canonical_tree_node().ok()?,Node::Object(1)){return None}
    let Text::Contiguous(key)=value.canonical_tree_key(0).ok()? else{return None};
    let tag=tag(key)?;
    let source=unsafe{&*(std::ptr::from_ref(value).cast::<PackValue<M,true,true>>())};
    Some((tag,source))
}

impl<M:ArtifactCanonicalJsonTree,const RECORD:bool,const TAGGED_KEY:bool> PackValue<M,RECORD,TAGGED_KEY>{
    fn intrinsic(&self,path:&[usize])->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{
        let ordinals=if RECORD{
            let Some((0,ordinals))=path.split_first() else{return Err(projection_path_error())};
            ordinals
        }else{path};
        let mut value:&dyn ArtifactCanonicalJsonTree=if TAGGED_KEY{self.0.canonical_tree_child(0)?}else{&self.0};
        for ordinal in ordinals{value=value.canonical_tree_child(*ordinal)?;}
        Ok(value)
    }
}

fn intrinsic_view(value:&dyn ArtifactCanonicalJsonTree)->Result<View<'_>,ValueError>{
    if let Some(bytes)=value.canonical_tree_octets(){return Ok(View::IntrinsicBytes(bytes))}
    Ok(match value.canonical_tree_node()?{
        Node::Null=>View::IntrinsicNull,
        Node::Bool(value)=>View::IntrinsicBool(value),
        Node::I64(value)=>View::IntrinsicNumber(Number::Int(value)),
        Node::U64(value)=>View::IntrinsicNumber(Number::UInt(value)),
        Node::F32(value)=>View::IntrinsicNumber(Number::Float(f64::from(value))),
        Node::F64(value)=>View::IntrinsicNumber(Number::Float(value)),
        Node::String(text)|Node::Text(Text::Contiguous(text))=>View::IntrinsicText(text),
        Node::Array(length)=>View::IntrinsicArray(length),
        Node::Object(length)=>View::IntrinsicObject(length),
        _=>return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Pack Value requires a native intrinsic field projection")),
    })
}

fn intrinsic_key(value:&dyn ArtifactCanonicalJsonTree,ordinal:usize)->Result<&str,ValueError>{
    match value.canonical_tree_key(ordinal)?{
        Text::Contiguous(key)=>Ok(key),
        Text::Native(_)|Text::Octets(_)|Text::PrefixedOctets { .. }=>Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"Pack Value requires a contiguous intrinsic key projection")),
    }
}

impl<M:ArtifactCanonicalJsonTree,const RECORD:bool,const TAGGED_KEY:bool> FieldProjectionSource for PackValue<M,RECORD,TAGGED_KEY>{
    fn projection_view(&self,path:&[usize])->Result<View<'_>,ValueError>{
        if RECORD&&path.is_empty(){return Ok(View::Record(&[1]))}
        intrinsic_view(self.intrinsic(path)?)
    }

    fn projection_key(&self,path:&[usize],ordinal:usize)->Result<&str,ValueError>{
        intrinsic_key(self.intrinsic(path)?,ordinal)
    }
}

#[repr(transparent)]
struct FieldPackValue<M>(M);

pub(super) fn tagged_field<'a,M:ArtifactCanonicalJsonTree>(value:&'a M,field:&str,tag:impl FnOnce(&str)->Option<u64>)->Option<(u64,&'a dyn FieldProjectionSource)>{
    if !matches!(value.canonical_tree_node().ok()?,Node::Object(length) if length>0){return None}
    if intrinsic_key(value,0).ok()?!=field{return None}
    let View::IntrinsicText(name)=intrinsic_view(value.canonical_tree_child(0).ok()?).ok()? else{return None};
    let tag=tag(name)?;
    let body=unsafe{&*(std::ptr::from_ref(value).cast::<FieldPackValue<M>>())};
    Some((tag,body))
}

impl<M:ArtifactCanonicalJsonTree> FieldPackValue<M>{
    fn descendant(&self,path:&[usize])->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{
        let [0,first,tail @ ..]=path else{return Err(projection_path_error())};
        let mut value=self.0.canonical_tree_child(first.checked_add(1).ok_or_else(projection_path_error)?)?;
        for ordinal in tail{value=value.canonical_tree_child(*ordinal)?;}
        Ok(value)
    }
}

impl<M:ArtifactCanonicalJsonTree> FieldProjectionSource for FieldPackValue<M>{
    fn projection_view(&self,path:&[usize])->Result<View<'_>,ValueError>{
        match path{
            []=>Ok(View::Record(&[1])),
            [0]=>match self.0.canonical_tree_node()?{
                Node::Object(length) if length>0=>Ok(View::IntrinsicObject(length-1)),
                _=>Err(projection_path_error()),
            },
            _=>intrinsic_view(self.descendant(path)?),
        }
    }

    fn projection_key(&self,path:&[usize],ordinal:usize)->Result<&str,ValueError>{
        if path==[0]{return intrinsic_key(&self.0,ordinal.checked_add(1).ok_or_else(projection_path_error)?)}
        intrinsic_key(self.descendant(path)?,ordinal)
    }
}

#[cfg(test)]
mod tests{
    use super::*;

    struct PrefixedOctetKeyFixture;
    impl ArtifactCanonicalJsonTree for PrefixedOctetKeyFixture{
        fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(1))}
        fn canonical_tree_key(&self,ordinal:usize)->Result<Text<'_>,ValueError>{
            if ordinal==0{Ok(Text::PrefixedOctets{prefix:"data:",source:semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(b"key")})}else{Err(projection_path_error())}
        }
    }

    struct OctetKeyFixture;
    impl ArtifactCanonicalJsonTree for OctetKeyFixture{
        fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(1))}
        fn canonical_tree_key(&self,ordinal:usize)->Result<Text<'_>,ValueError>{
            if ordinal==0{Ok(Text::Octets(semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(b"key")))}else{Err(projection_path_error())}
        }
    }

    #[test]
    fn intrinsic_key_refuses_octet_backed_text(){
        assert!(intrinsic_key(&OctetKeyFixture,0).is_err());
        assert!(source::<_,false>(&PrefixedOctetKeyFixture).projection_key(&[],0).is_err());
        assert!(tagged_key(&PrefixedOctetKeyFixture,|_|Some(1)).is_none());
        assert_eq!(intrinsic_key(&TaggedFixture(String::new()),0).unwrap(),"SetName");
    }

    struct TaggedFixture(String);
    impl ArtifactCanonicalJsonTree for TaggedFixture{
        fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(1))}
        fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{
            if ordinal==0{Ok(&self.0)}else{Err(projection_path_error())}
        }
        fn canonical_tree_key(&self,ordinal:usize)->Result<Text<'_>,ValueError>{
            if ordinal==0{Ok(Text::Contiguous("SetName"))}else{Err(projection_path_error())}
        }
    }

    #[test]
    fn tagged_key_projection_selects_the_payload_before_pack_framing(){
        let value=TaggedFixture(String::from("name"));
        let (tag,body)=tagged_key(&value,|key|(key=="SetName").then_some(300)).unwrap();
        assert_eq!(tag,300);
        assert!(matches!(body.projection_view(&[]).unwrap(),View::Record([1])));
        assert!(matches!(body.projection_view(&[0]).unwrap(),View::IntrinsicText(text) if std::ptr::eq(text.as_ptr(),value.0.as_ptr())));
        assert!(tagged_key(&value,|_|None).is_none());
        assert!(tagged_key(&value.0,|_|Some(300)).is_none());
    }

    struct FieldFixture{kind:String,detail:TaggedFixture}
    impl ArtifactCanonicalJsonTree for FieldFixture{
        fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(2))}
        fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{
            match ordinal{0=>Ok(&self.kind),1=>Ok(&self.detail),_=>Err(projection_path_error())}
        }
        fn canonical_tree_key(&self,ordinal:usize)->Result<Text<'_>,ValueError>{
            match ordinal{0=>Ok(Text::Contiguous("mutation")),1=>Ok(Text::Contiguous("detail")),_=>Err(projection_path_error())}
        }
    }

    #[test]
    fn tagged_field_record_preserves_nested_projected_pack_bytes(){
        use semio_framework_value::DslValue;
        let text="Fachwerk Δ ".repeat(128);
        let operation=FieldFixture{kind:String::from("setDetails"),detail:TaggedFixture(text.clone())};
        let (tag,body)=tagged_field(&operation,"mutation",|name|(name=="setDetails").then_some(300)).unwrap();
        assert_eq!(tag,300);
        assert!(tagged_field(&operation,"other",|_|Some(300)).is_none());
        assert_eq!(body.projection_key(&[0],0).unwrap(),"detail");
        assert_eq!(body.projection_key(&[0,0],0).unwrap(),"SetName");
        projection_matches_owned_body(body,&DslValue::Object(vec![("detail".into(),DslValue::Object(vec![("SetName".into(),DslValue::String(text))]))]));
    }

    #[test]
    fn tagged_key_record_body_matches_the_authored_owned_pack_encoding(){
        use semio_framework_value::DslValue;
        for text in [String::new(),"Fachwerk Δ".to_owned(),"Fachwerk Δ ".repeat(128)]{
            let operation=TaggedFixture(text.clone());
            let(_,body)=tagged_key(&operation,|_|Some(300)).unwrap();
            projection_matches_owned_body(body,&DslValue::String(text));
        }
    }

    fn projection_matches_owned_body(body:&dyn FieldProjectionSource,value:&semio_framework_value::DslValue){
        use semio_framework_value::{RetainedCloneGrant,testing::fx};
        use semio_os_pack::{pack_rt,record::BorrowedProjectedPackCursor};
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:131072,maximum_depth:64};
        let expected=pack_rt::encode_wire_value(value);
        for cut in [1,64,usize::MAX]{
            let mut cursor=BorrowedProjectedPackCursor::default();
            let mut output=Vec::new();
            for index in 0..100_000{
                if index==cut||cursor.is_complete(){break}
                let mut bytes=[0;3];
                let step=fx(grant,|effect|cursor.advance(body,pack_rt::wire_value_spec(),&mut bytes,effect)).unwrap();
                output.extend_from_slice(&bytes[..step.written_bytes]);
            }
            assert!(expected.starts_with(&output));
            if cut==usize::MAX{assert!(cursor.is_complete());assert_eq!(output,expected);}
            for _ in 0..100_000{
                if cursor.terminal_is_empty(){break}
                fx(grant,|effect|cursor.close(effect)).unwrap();
            }
            assert!(cursor.terminal_is_empty());
        }
    }

    #[test]
    fn raw_and_document_value_projections_borrow_the_same_original_value(){
        let value=String::from("original value");
        let raw=source::<_,false>(&value);
        let document=source::<_,true>(&value);
        assert!(matches!(raw.projection_view(&[]).unwrap(),View::IntrinsicText(text) if std::ptr::eq(text.as_ptr(),value.as_ptr())));
        assert!(matches!(document.projection_view(&[]).unwrap(),View::Record([1])));
        assert!(matches!(document.projection_view(&[0]).unwrap(),View::IntrinsicText(text) if std::ptr::eq(text.as_ptr(),value.as_ptr())));
    }
}
