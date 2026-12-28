use crate::{BorrowedShape,BorrowedRecordSpec,ValueError,NativeEncodeControl};
use semio_framework_value::{DslValue,SharedUtf8,ValueType,paged::{PagedUtf8,PagedBytes,PagedMap}};
/// 🫳️ An authored field exposes its finite lazy borrowed schema without constructing metadata owners.
pub trait BorrowedDslField {
    const SHAPE:BorrowedShape;
}
/// 📑️ An authored record returns only static metadata references and lazy shape producers.
pub trait BorrowedDslRecord {
    const RECORD:BorrowedRecordSpec;
}
/// 🌿️ An authored tagged sum exposes immutable literal identities and original variant metadata.
pub trait BorrowedDslVariants {
    const VARIANTS:&'static[(&'static str,fn()->BorrowedRecordSpec)];
    fn projected_borrowed_variant_identity(&self)->(&'static str,usize,BorrowedRecordSpec);
    fn projected_borrowed_variant_view(&self,path:&[usize])->Result<crate::native_encoding::FieldProjectionView<'_>,ValueError>;
    fn projected_borrowed_variant_key(&self,_path:&[usize],_index:usize)->Result<&str,ValueError>{Err(crate::native_encoding::projection_path_error())}
    fn projected_borrowed_variant_key_view(&self,path:&[usize],index:usize)->Result<crate::native_encoding::TextReadView<'_>,ValueError>{self.projected_borrowed_variant_key(path,index).map(crate::native_encoding::TextReadView::from_str)}
    fn projected_borrowed_variant_work_bound(_path:&[usize])->Result<u64,ValueError>{Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"borrowed variant has no projection work bound"))}
    fn projected_borrowed_variant_key_work_bound(_path:&[usize],_index:usize)->Result<u64,ValueError>{Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"borrowed variant has no key work bound"))}
}

/// 🏭️ A finite static producer returns original borrowed metadata under the caller control.
#[derive(Clone,Copy)]
pub struct BorrowedRecordSpecProducer{produce:fn()->BorrowedRecordSpec}
impl BorrowedRecordSpecProducer{
 /// 🌱️ Binds one required authored record without an owned schema factory.
 pub const fn of<T:BorrowedDslRecord>()->Self{Self{produce:borrowed_record::<T>}}
 /// ⛽️ Reads a static descriptor using the same cumulative output control and progress callback.
 pub fn encode(&self,control:&mut NativeEncodeControl<'_>)->Result<BorrowedRecordSpec,ValueError>{control.checkpoint()?;control.step()?;Ok((self.produce)())}
 /// 🛬️ Reads the same immutable declaration through the original input observer.
 pub fn decode(&self,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<BorrowedRecordSpec,ValueError>{control.checkpoint()?;control.step()?;Ok((self.produce)())}
}

macro_rules! borrowed_scalar_fields {
    ($shape:ident;$($owner:ty),+)=>{$(impl BorrowedDslField for $owner{const SHAPE:BorrowedShape=BorrowedShape::$shape;})+};
}
borrowed_scalar_fields!(Bool;bool);
borrowed_scalar_fields!(Int;i8,i16,i32,i64,isize);
borrowed_scalar_fields!(UInt;u8,u16,u32,u64,usize);
borrowed_scalar_fields!(Float;f32,f64);
borrowed_scalar_fields!(Text;String,SharedUtf8);
impl<const N:usize> BorrowedDslField for PagedUtf8<N>{const SHAPE:BorrowedShape=BorrowedShape::Text;}
impl<const N:usize> BorrowedDslField for PagedBytes<N>{const SHAPE:BorrowedShape=BorrowedShape::Bytes64;}
impl BorrowedDslField for crate::ExprValue{const SHAPE:BorrowedShape=BorrowedShape::Expr;}
borrowed_scalar_fields!(Wire;crate::Wire);
borrowed_scalar_fields!(Value;DslValue);
borrowed_scalar_fields!(Value;ValueType);
/// 🔗️ Reads a finite shape while retaining lazy recursive type edges.
pub fn borrowed_field_shape<T:BorrowedDslField>()->BorrowedShape{T::SHAPE}
/// 📚️ Reads one statically authored record without a schema allocation or eager recursion.
pub fn borrowed_record<T:BorrowedDslRecord>()->BorrowedRecordSpec{T::RECORD}
/// 📏️ Resolves authored unit metadata during constant construction.
pub const fn borrowed_unit(symbol:&'static str)->&'static semio_framework_dsl::UnitSpec{match semio_framework_dsl::unit_by_symbol(symbol){Some(unit)=>unit,None=>panic!("borrowed schema declares an unknown unit")}}
impl<T:BorrowedDslField> BorrowedDslField for Box<T>{const SHAPE:BorrowedShape=T::SHAPE;}
impl<T:BorrowedDslRecord> BorrowedDslRecord for Box<T>{const RECORD:BorrowedRecordSpec=T::RECORD;}
impl<T:BorrowedDslField> BorrowedDslField for Vec<T>{const SHAPE:BorrowedShape=BorrowedShape::List(borrowed_field_shape::<T>);}
impl<T:BorrowedDslField,const N:usize> BorrowedDslField for semio_framework_value_persistent::list::PagedList<T,N>{const SHAPE:BorrowedShape=BorrowedShape::List(borrowed_field_shape::<T>);}
impl<T:BorrowedDslField,const N:usize> BorrowedDslField for PagedMap<T,N>{const SHAPE:BorrowedShape=BorrowedShape::Map(borrowed_field_shape::<T>);}
impl<T:BorrowedDslField> BorrowedDslField for std::collections::BTreeMap<String,T>{const SHAPE:BorrowedShape=BorrowedShape::Map(borrowed_field_shape::<T>);}
impl<T:BorrowedDslField> BorrowedDslField for semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap<String,T>{const SHAPE:BorrowedShape=BorrowedShape::Map(borrowed_field_shape::<T>);}
impl<T:BorrowedDslField,const N:usize> BorrowedDslField for [T;N]{const SHAPE:BorrowedShape=BorrowedShape::Tuple(borrowed_field_shape::<T>,Some(N));}
