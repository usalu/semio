//! 🧪️ One operation of every wire kind encodes and commits through the identity cursor.
use super::*;
use semio_framework_dsl_record::{BorrowedFieldSpec,BorrowedRecordSpec,BorrowedShape,RecordLayout,native_encoding::{FieldProjectionSource,FieldProjectionView}};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode,ArtifactCanonicalJsonText};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_os_store_canonical_json::ArtifactCanonicalJson;
use semio_os_store_one_item_publication::lifted_prepared_operation_wire::tagged_pack_source;
use semio_os_store_operation_wire::{ArtifactOperationEncoded,ArtifactOperationText,ArtifactOperationTextNode,ArtifactPreparedOperationError};
use semio_os_vcs::io::binary::entity_identity::testing::fixture_identity;

struct Name{text:String,quote:u64}
impl FieldProjectionSource for Name{
    fn projection_view(&self,path:&[usize])->Result<FieldProjectionView<'_>,ValueError>{
        match path{
            []=>Ok(FieldProjectionView::Record(&[1])),
            [0]=>Ok(FieldProjectionView::Text(&self.text)),
            _=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"name fixture path")),
        }
    }
    fn projection_work_demand(&self,path:&[usize])->Result<u64,ValueError>{Ok(if path.is_empty(){0}else{self.quote})}
}
static FIELDS:[BorrowedFieldSpec;1]=[BorrowedFieldSpec::new(1,"name",BorrowedShape::Text)];
fn pack(body:&Name)->ArtifactPreparedOperationSource<'_>{ArtifactPreparedOperationSource::Pack{tag:5,body,spec:BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&FIELDS}}}

struct Scalar(&'static str);
impl ArtifactCanonicalJson for Scalar{
    fn canonical_json_node(&self,_:&[usize])->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{Ok(ArtifactCanonicalJsonNode::String(self.0))}
    fn canonical_json_key(&self,_:&[usize],_:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{Err(ValueError::literal(ValueRefusalKind::InvalidValue,"a scalar has no key"))}
}
impl ArtifactOperationText for Scalar{
    fn operation_text_node(&self,_:&[usize])->Result<ArtifactOperationTextNode<'_>,ValueError>{Ok(ArtifactOperationTextNode::Scalar)}
    fn operation_text_scalar(&self,_:&[usize],offset:usize,output:&mut[u8])->Result<(usize,bool),ArtifactPreparedOperationError>{
        let rest=&self.0.as_bytes()[offset..];let count=rest.len().min(output.len());
        output[..count].copy_from_slice(&rest[..count]);
        Ok((count,count==rest.len()))
    }
}
impl ArtifactOperationEncoded for Scalar{
    fn encode_once(&self)->Result<Vec<u8>,ValueError>{Ok(self.0.as_bytes().to_vec())}
}

fn close(mut cursor:OperationIdentityCursor){
    for _ in 0..4096{
        let demand=cursor.cursor.retirement_demands().unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:0,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth.max(1)};
        let(step,_)=semio_framework_value::testing::with_effect(grant,OPERATION_IDENTITY_STEP_WORK,&mut None,|effect|cursor.cursor.close(effect));
        if step.unwrap().complete{return;}
    }
    panic!("the identity cursor never retired");
}

fn authored<'a>(source:impl Fn()->ArtifactPreparedOperationSource<'a>)->Vec<u8>{
    let mut identity=fixture_identity();
    let mut bytes=Vec::new();
    let mut cursor=OperationIdentityCursor::new();
    let charged=identity.encode(|control|{let before=control.owned_bytes();cursor.encode_into(source(),&mut bytes,control)?;Ok::<_,ValueError>(control.owned_bytes()-before)}).unwrap();
    assert!(charged<=2*bytes.len()+(1<<16),"{charged} bytes charged for {} bytes of wire",bytes.len());
    close(cursor);
    let mut cursor=OperationIdentityCursor::new();
    let(_,payload)=identity.encode(|control|cursor.commit(source(),(1,2,3),control)).unwrap();
    close(cursor);
    assert_eq!(payload,*semio_framework_hash::hash(&bytes).as_bytes());
    bytes
}

#[test]
fn every_wire_kind_authors_through_the_identity_cursor(){
    let text=Scalar("ab");
    assert_eq!(authored(||ArtifactPreparedOperationSource::CanonicalJson{header:&[1,6],body:&text}),b"\x01\x06\"ab\"");
    assert_eq!(authored(||ArtifactPreparedOperationSource::HexJson{header:&[1,6],prefix:b"snapshot=",body:&text}),b"\x01\x06snapshot=22616222");
    assert!(authored(||ArtifactPreparedOperationSource::Text{header:&[1,5],body:&text}).starts_with(&[1,5]));
    assert_eq!(authored(||ArtifactPreparedOperationSource::Encoded{body:&text}),b"ab");
    for name in ["ab".to_string(),"x".repeat(700_000)]{
        let body=Name{text:name,quote:0};
        let bytes=authored(||pack(&body));
        assert!(bytes.starts_with(&[1,5])&&bytes.windows(body.text.len()).any(|window|window==body.text.as_bytes()));
    }
}

#[derive(Clone,Debug,PartialEq,semio_framework_dsl_record_derive::DslEnum)]
enum Authored{
    Rename{name:String},
    Tag{tags:Vec<String>},
}

#[test]
fn a_derived_operation_whose_projection_quotes_work_authors_through_the_identity_cursor(){
    for edit in [Authored::Rename{name:"ab".into()},Authored::Tag{tags:vec!["a".into(),"b".repeat(200)]}]{
        let source=||tagged_pack_source(&edit,&[3,4]).expect("a derived operation has a tagged pack source");
        let ArtifactPreparedOperationSource::Pack{tag,body,..}=source() else{panic!("a derived operation is a Pack source")};
        assert!(body.projection_work_demand(&[]).unwrap()>0,"the law needs a source whose projection quotes work");
        assert!(authored(source).starts_with(&[1,tag as u8]));
    }
}

#[test]
fn the_first_pack_quote_fits_one_turn_on_native_and_wasm32(){
    let quote=|bits:u64|{let height=(bits+3)/4;(3*height+4)+(2*height+16+8)+1};
    assert_eq!((quote(32),quote(64)),(69,109));
    let body=Name{text:"ab".into(),quote:0};
    let mut identity=fixture_identity();
    let mut cursor=OperationIdentityCursor::new();
    let mut span=[0;64];
    identity.encode(|control|{
        control.begin_stage(0)?;
        for _ in 0..2{cursor.step(pack(&body),&mut span,control,0)?;}
        Ok::<_,ValueError>(())
    }).unwrap();
    assert_eq!(cursor.cursor.next_work_demand(pack(&body)).unwrap(),quote(u64::from(usize::BITS)));
    assert!(quote(32)>OPERATION_IDENTITY_STEP_WORK&&quote(64)<=OPERATION_IDENTITY_TURN_WORK);
    close(cursor);
}

#[test]
fn a_quote_above_one_turn_is_refused_by_name(){
    let body=Name{text:"ab".into(),quote:OPERATION_IDENTITY_TURN_WORK};
    let mut identity=fixture_identity();
    let mut cursor=OperationIdentityCursor::new();
    let error=identity.encode(|control|cursor.encode_into(pack(&body),&mut Vec::new(),control)).unwrap_err();
    assert_eq!(error.kind,ValueRefusalKind::WorkLimit);
    close(cursor);
}
