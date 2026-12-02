//! 🗃️ The literal flat native GIS map records: the record layer of the native Pack, SQLite and DSL text projections, derived once here so the snapshot crate only converts to and from them.

use semio_framework_dsl_record::DslField;
use semio_framework_value::ValueError;

#[derive(semio_framework_dsl_record_derive::DslRecord)]pub struct Child{pub child_id:String,pub artifact_id:String,pub artifact_kind:String,pub standard:String,pub subset:String}
#[derive(semio_framework_dsl_record_derive::DslScalar)]pub enum Kind{Null,Boolean,Unsigned,Signed,Float,Text,Bytes,Array,Object}
pub struct Octets(pub semio_framework_dsl_record::RecordBytes);
impl DslField for Octets{
 fn shape()->semio_framework_dsl_record::Shape{<semio_framework_dsl_record::RecordBytes as DslField>::shape()}
 fn shape_controlled<C:semio_framework_dsl_record::NativeSchemaControl>(control:&mut C)->Result<semio_framework_dsl_record::Shape,ValueError>{<semio_framework_dsl_record::RecordBytes as DslField>::shape_controlled(control)}
 fn projection_view(&self,path:&[usize])->Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>,ValueError>{self.0.projection_view(path)}
 fn to_value(&self)->semio_framework_dsl_record::FieldValue{self.0.to_value()}
 fn from_value(value:&semio_framework_dsl_record::FieldValue)->Result<Self,String>{<semio_framework_dsl_record::RecordBytes as DslField>::from_value(value).map(Self)}
 fn from_value_controlled(value:&semio_framework_dsl_record::FieldValue,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Self,ValueError>{<semio_framework_dsl_record::RecordBytes as DslField>::from_value_controlled(value,control).map(Self)}
 fn to_value_controlled(&self,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<semio_framework_dsl_record::FieldValue,ValueError>{self.0.to_value_controlled(control)}
}
#[derive(semio_framework_dsl_record_derive::DslRecord)]pub struct Member{pub name:String,pub value:u64}
#[derive(semio_framework_dsl_record_derive::DslRecord)]pub struct Value{pub kind:Kind,pub boolean:Option<bool>,pub unsigned:Option<u64>,pub signed:Option<i64>,pub float:Option<f64>,pub text:Option<String>,pub bytes:Option<Octets>,pub items:Vec<u64>,pub members:Vec<Member>}
#[derive(semio_framework_dsl_record_derive::DslRecord)]pub struct Feature{pub id:String,pub value:u64}
#[derive(semio_framework_dsl_record_derive::DslRecord)]#[dsl(extension="gismap")]pub struct Map{pub positions:Vec<Feature>,pub routes:Vec<Feature>,pub regions:Vec<Feature>,pub drawing:Child,pub image:Option<Child>,pub value:Child,pub values:Vec<Value>}
impl semio_framework_dsl_record::BorrowedDslField for Octets{const SHAPE:semio_framework_dsl_record::BorrowedShape=semio_framework_dsl_record::BorrowedShape::Bytes64;}
