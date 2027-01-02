//! 🛫️ Explicit owned field projection under one native output control.
use super::{DslField,DslVariants,FieldValue,RecordValue,NativeEncodeControl,ValueError,RecordFields};
#[path="🧮️expression/🦀️.rs"]
mod expression;
pub use expression::{BorrowedExpressionSource,BorrowedExpressionView,RetainedExpressionCursor,RetainedExpressionStep};
#[path = "🌿️canonical-pack.rs"]
mod canonical_pack;
pub use canonical_pack::{intrinsic_pack_key, intrinsic_pack_view};
#[path = "⏱️projection-work/🦀️.rs"]
mod projection_work;
pub use projection_work::{
    add_projection_work_bound, leaf_projection_work_bound, maximum_projection_work_bound,
    ordinal_projection_work_bound, sequence_key_work_bound, sequence_projection_work_bound,
};
pub use semio_framework_value_paged_text::paged_text::{IndexedText,IndexedTextIdentity,TextReadSource,TextReadView};

/// 🔎️ One immutable authored field at an ordinal path, without constructing a source mirror.
pub enum FieldProjectionView<'a>{Absent,Bool(bool),Int(i64),UInt(u64),Float(f64),Enum(u32),Text(&'a str),TextSource(TextReadView<'a>),Bytes(&'a [u8]),BytesSource(&'a dyn semio_framework_value::paged::ByteReadSource),Record(&'static [u16]),List(usize),Tuple(usize),Map(usize),Block,Statements(usize),Wire(Option<bool>),Expr(&'a dyn BorrowedExpressionSource),IntrinsicNull,IntrinsicBool(bool),IntrinsicNumber(semio_framework_value::Number),IntrinsicText(&'a str),IntrinsicTextSource(TextReadView<'a>),IntrinsicBytes(&'a [u8]),IntrinsicBytesSource(&'a dyn semio_framework_value::paged::ByteReadSource),IntrinsicArray(usize),IntrinsicObject(usize)}

impl<'a> FieldProjectionView<'a> {
    /// 🧵️ Lends a native chunk owner directly to a bounded intrinsic Pack cursor.
    pub fn intrinsic_native_text(text: &'a (dyn semio_framework_value::paged::Utf8Text + Sync)) -> Self {
        Self::IntrinsicTextSource(TextReadView::from_native(text))
    }
    /// 📄️ Lends paged UTF-8 directly to a bounded intrinsic Pack cursor without flattening its owner.
    pub fn intrinsic_paged_text<const N: usize>(text: &'a semio_framework_value::paged::PagedUtf8<N>) -> Self {
        Self::IntrinsicTextSource(TextReadView::from_chunks(text.retained_chunks(), text.len()))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🌱️ The retained operation keeps this source immutable until projection and publication finish.
pub trait FieldProjectionSource{
    /// 🪙️ Sources requiring an allocation effect refuse direct traversal and byte reads.
    fn projection_requires_funding(&self)->bool{false}
    /// 🪪️ Identifies the retained original payload even when its inline ownership header moves.
    fn projection_identity(&self)->usize{self as *const Self as *const () as usize}
    fn projection_view(&self,path:&[usize])->Result<FieldProjectionView<'_>,ValueError>;
    /// ⏱️ Quotes a bounded extra Work ceiling without traversing or allocating the original field.
    fn projection_work_demand(&self,_path:&[usize])->Result<u64,ValueError>{Ok(0)}
    /// 📬️ Borrows one field under the caller's original effect; denial returns None before visiting it.
    /// Custom implementations must preserve the issued source lease and retain any pending custody until settlement.
    fn projection_view_funded<'a>(&'a self,path:&[usize],effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<FieldProjectionView<'a>>,ValueError>{
        let work=self.projection_work_demand(path)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),semio_framework_value::RetirementDemand{depth:1,..Default::default()})||effect.remaining_work_units()?<work{return Ok(None)}
        if work!=0{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"nonzero field projection Work requires its authored funded port"))}
        self.projection_view(path).map(Some)
    }
    /// 🔤️ Borrows one output key from the same ordinal source without scanning previous entries.
    fn projection_key(&self,_path:&[usize],_index:usize)->Result<&str,ValueError>{Err(ValueError::new(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"field owner has no retained ranked key projection"))}
    /// ⏱️ Quotes a bounded extra Work ceiling without visiting the original ranked key.
    fn projection_key_work_demand(&self,_path:&[usize],_index:usize)->Result<u64,ValueError>{Ok(0)}
    /// 📬️ Borrows one ranked key under the caller's original effect without retaining a replacement owner.
    fn projection_key_view_funded<'a>(&'a self,path:&[usize],index:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<TextReadView<'a>>,ValueError>{
        let work=self.projection_key_work_demand(path,index)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),semio_framework_value::RetirementDemand{depth:1,..Default::default()})||effect.remaining_work_units()?<work{return Ok(None)}
        if work!=0{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"nonzero key projection Work requires its authored funded port"))}
        self.projection_key_view(path,index).map(Some)
    }
    /// 🌿️ Borrows native key bytes without requiring contiguous string custody.
    fn projection_key_view(&self,path:&[usize],index:usize)->Result<TextReadView<'_>,ValueError>{self.projection_key(path,index).map(TextReadView::from_str)}
}
impl<T:DslField> FieldProjectionSource for T{
    fn projection_identity(&self)->usize{DslField::projection_identity(self)}
    fn projection_view(&self,path:&[usize])->Result<FieldProjectionView<'_>,ValueError>{DslField::projection_view(self,path)}
    fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{DslField::projection_key(self,path,index)}
    fn projection_key_view(&self, path: &[usize], index: usize) -> Result<TextReadView<'_>, ValueError> {
        DslField::projection_key_view(self, path, index)
    }
}

/// 🪙️ Pays one projection read from the caller's effect: false while the grant cannot cover it, so the read waits for a later turn.
pub fn pay_projection_work(work:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),semio_framework_value::RetirementDemand{depth:1,..Default::default()})||effect.remaining_work_units()?<work{return Ok(false)}
    if !effect.performed(work)?{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"field projection exceeded its Work grant"))}
    Ok(true)
}

#[cfg(test)]
mod projection_payment_tests {
    use super::*;

    #[test]
    fn a_quoted_projection_read_waits_for_a_grant_that_covers_it_and_is_charged_once() {
        use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut wallet = AuthoringWallet::new(grant, 1024);
        let short = wallet.run(grant, 2, |effect| pay_projection_work(3, effect)).unwrap().unwrap();
        assert!(!short.output.unwrap());
        assert_eq!(short.performed, 0);
        let paid = wallet.run(grant, 3, |effect| pay_projection_work(3, effect)).unwrap().unwrap();
        assert!(paid.output.unwrap());
        assert_eq!(paid.performed, 3);
    }
}

/// 🧭️ Refuses a path outside the same retained source owner.
pub fn projection_path_error()->ValueError{ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained field projection source path changed")}

#[path="🛬️receiving/🦀️.rs"]
mod receiving;

struct FieldProjectionFrame{value:FieldValue,kind:u8,length:usize,next:usize,position:usize,ids:&'static [u16],key:Option<String>,key_length:usize,indexed_identity:Option<IndexedTextIdentity>,utf8:[u8;4],utf8_len:u8,utf8_need:u8}
struct FrameOwned{value:FieldValue,key:Option<String>}
semio_framework_value::artifact_retire_struct!(FrameOwned{value,key});
impl semio_framework_value::retirement::RetireOwned for FieldProjectionFrame{
    type RetirementCursor=<FrameOwned as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self)->Self::RetirementCursor{let Self{value,key,..}=self;semio_framework_value::retirement::RetireOwned::retirement_seed(FrameOwned{value,key})}
    fn controlled_retirement_supported()->bool{<FrameOwned as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported()}
}

#[derive(Clone,Copy,Default)]
struct FieldProjectionMeasureFrame{kind:u8,length:usize,next:usize,key:bool}

/// ➡️ Projects one immutable source into its admitted field candidate across caller grants.
pub struct RetainedFieldProjection{source_identity:usize,frames:Vec<FieldProjectionFrame>,path:Vec<usize>,complete:Option<FieldValue>,fault_value:Option<FieldValue>,phase:u8,enter:bool,position:usize,measure_frames:[FieldProjectionMeasureFrame;65],measure_path:[usize;64],measure_depth:usize,measure_enter:bool,measure_started:bool,measure_limit:Option<usize>,measure_complete:Option<usize>,measure_bytes:usize}
impl RetainedFieldProjection{
    /// 🔑️ Captures the retained primary source identity without visiting or cloning its payload.
    pub fn new<T:FieldProjectionSource+?Sized>(source:&T)->Self{Self{source_identity:source.projection_identity(),frames:Vec::new(),path:Vec::new(),complete:None,fault_value:None,phase:0,enter:true,position:0,measure_frames:[FieldProjectionMeasureFrame::default();65],measure_path:[0;64],measure_depth:0,measure_enter:true,measure_started:false,measure_limit:None,measure_complete:None,measure_bytes:0}}
    /// 📊️ Reports completed scalar and structural projection units.
    pub fn position(&self)->usize{self.position}
    /// 📏️ Measures exact candidate payload and slot demand from the immutable source before allocation.
    pub fn measure_step<T:FieldProjectionSource+?Sized>(&mut self,source:&T,maximum_units:usize,maximum_source_bytes:usize,control:&mut NativeEncodeControl<'_>)->Result<Option<usize>,ValueError>{
        use FieldProjectionView as V;
        use semio_framework_value::ValueRefusalKind as K;
        if maximum_units==0{return Ok(None)}
        if self.source_identity!=source.projection_identity()||self.phase!=0||self.measure_limit.is_some_and(|limit|limit!=maximum_source_bytes){return Err(projection_path_error())}
        if let Some(bytes)=self.measure_complete{return Ok(Some(bytes))}
        self.measure_limit=Some(maximum_source_bytes);
        for _ in 0..maximum_units{
            control.checkpoint()?;
            if self.measure_enter{
                let depth=if self.measure_started{self.measure_depth}else{0};
                if depth>=65{return Err(ValueError::new(K::DepthLimit,"retained source demand exceeds depth limit"))}
                let mut frame=FieldProjectionMeasureFrame::default();
                let (count,width)=match source.projection_view(&self.measure_path[..depth])?{
                    V::Text(text)|V::IntrinsicText(text)=>(text.len(),1),V::TextSource(text)|V::IntrinsicTextSource(text)=>(text.len(),1),V::Bytes(bytes)|V::IntrinsicBytes(bytes)=>(bytes.len(),1),V::BytesSource(bytes)|V::IntrinsicBytesSource(bytes)=>(bytes.byte_len(),1),
                    V::Record(ids)=>{if ids.len()>256{return Err(ValueError::new(K::OwnershipLimit,"retained record exceeds declared field capacity"))}frame.kind=3;frame.length=ids.len();(ids.len(),size_of::<(u16,FieldValue)>())},
                    V::List(length)|V::Tuple(length)=>{frame.kind=4;frame.length=length;(length,size_of::<FieldValue>())},
                    V::Map(length)=>{frame.kind=7;frame.length=length;(length,size_of::<(String,FieldValue)>())},
                    V::Statements(length)=>{frame.kind=13;frame.length=length;(length,size_of::<(String,RecordValue)>())},
                    V::Wire(_)=>{frame.kind=12;frame.length=9;(1,size_of::<super::WireValue>())},
                    V::Block=>{frame.kind=6;frame.length=1;(1,size_of::<FieldValue>())},
                    V::IntrinsicArray(length)=>{frame.kind=10;frame.length=length;(length,size_of::<super::DslValue>())},
                    V::IntrinsicObject(length)=>{frame.kind=11;frame.length=length;(length,size_of::<(String,super::DslValue)>())},
                    _=>(0,1),
                };
                self.measure_charge(count,width,maximum_source_bytes)?;self.measure_frames[depth]=frame;self.measure_depth=depth+1;self.measure_started=true;self.measure_enter=false;
            }else{
                let depth=self.measure_depth.checked_sub(1).ok_or_else(projection_path_error)?;let frame=self.measure_frames[depth];
                if frame.next<frame.length{
                    if matches!(frame.kind,7|11|13)&&!frame.key{let key=source.projection_key(&self.measure_path[..depth],frame.next)?;self.measure_charge(key.len(),1,maximum_source_bytes)?;self.measure_frames[depth].key=true;}
                    else{if depth>=64{return Err(ValueError::new(K::DepthLimit,"retained source demand exceeds depth limit"))}self.measure_path[depth]=frame.next;self.measure_enter=true;}
                }else{
                    self.measure_depth-=1;
                    if self.measure_depth==0{self.measure_complete=Some(self.measure_bytes);self.position+=1;control.step()?;return Ok(self.measure_complete)}
                    let parent=&mut self.measure_frames[self.measure_depth-1];parent.next+=1;parent.key=false;
                }
            }
            self.position+=1;control.step()?;
        }
        Ok(None)
    }
    fn measure_charge(&mut self,count:usize,width:usize,maximum:usize)->Result<(),ValueError>{let next=count.checked_mul(width).and_then(|bytes|self.measure_bytes.checked_add(bytes)).filter(|bytes|*bytes<=maximum).ok_or_else(||ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit,"retained source demand exceeds admitted operation capacity"))?;self.measure_bytes=next;Ok(())}
    fn frame(view:FieldProjectionView<'_>,control:&mut NativeEncodeControl<'_>)->Result<FieldProjectionFrame,ValueError>{
        use FieldProjectionView as V;
        let mut frame=FieldProjectionFrame{value:FieldValue::Absent,kind:0,length:0,next:0,position:0,ids:&[],key:None,key_length:0,indexed_identity:None,utf8:[0;4],utf8_len:0,utf8_need:0};
        frame.value=match view{
            V::TextSource(_)|V::BytesSource(_)|V::IntrinsicBytesSource(_)|V::Expr(_)=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"native semantic source requires its direct retained encoding route")),
            V::Absent=>FieldValue::Absent,V::Bool(value)=>FieldValue::Bool(value),V::Int(value)=>FieldValue::Int(value),V::UInt(value)=>FieldValue::UInt(value),V::Float(value)=>FieldValue::Float(value),V::Enum(value)=>FieldValue::Enum(value),
            V::Text(text)=>{control.charge(text.len())?;let mut value=String::new();value.try_reserve_exact(text.len()).map_err(|_|ValueError::new(semio_framework_value::ValueRefusalKind::AllocationFailed,"retained field text allocation failed"))?;frame.kind=1;frame.length=text.len();FieldValue::Text(value)},
            V::Bytes(bytes)=>{frame.kind=2;frame.length=bytes.len();FieldValue::Bytes64(super::RecordBytes::default())},
            V::Record(ids)=>{if ids.len()>256{return Err(ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit,"retained record exceeds declared field capacity"))}frame.kind=3;frame.length=ids.len();frame.ids=ids;FieldValue::Record(RecordValue{fields:RecordFields::from_empty_slots(control.allocate_vec(ids.len())?)})},
            V::List(length)=>{frame.kind=4;frame.length=length;FieldValue::List(control.allocate_vec(length)?)},
            V::Tuple(length)=>{frame.kind=5;frame.length=length;FieldValue::Tuple(control.allocate_vec(length)?)},
            V::Map(length)=>{frame.kind=7;frame.length=length;FieldValue::Map(control.allocate_vec(length)?)},
            V::Statements(length)=>{frame.kind=13;frame.length=length;FieldValue::Statements(control.allocate_vec(length)?)},
            V::Wire(directed)=>{control.charge(size_of::<super::WireValue>())?;frame.kind=12;frame.length=9;FieldValue::Wire(super::WireValue{from:super::WireNode::default(),edge:directed.map(|directed|(directed,super::WireNode::default())),edge_label:super::WireEdgeLabel::default(),properties:super::DslValue::Null})},
            V::Block=>{control.charge(size_of::<FieldValue>())?;frame.kind=6;frame.length=1;FieldValue::Block(Box::new(FieldValue::Absent))},
            V::IntrinsicNull=>FieldValue::Value(super::DslValue::Null),V::IntrinsicBool(value)=>FieldValue::Value(super::DslValue::Bool(value)),V::IntrinsicNumber(value)=>FieldValue::Value(super::DslValue::Number(value)),
            V::IntrinsicTextSource(text)=>{let text=text.as_indexed().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"native semantic source requires its direct retained encoding route"))?;control.charge(text.len())?;let mut value=String::new();value.try_reserve_exact(text.len()).map_err(|_|ValueError::new(semio_framework_value::ValueRefusalKind::AllocationFailed,"retained intrinsic text allocation failed"))?;frame.kind=14;frame.length=text.len();frame.indexed_identity=Some(text.identity());FieldValue::Value(super::DslValue::String(value))},
            V::IntrinsicText(text)=>{control.charge(text.len())?;let mut value=String::new();value.try_reserve_exact(text.len()).map_err(|_|ValueError::new(semio_framework_value::ValueRefusalKind::AllocationFailed,"retained intrinsic text allocation failed"))?;frame.kind=8;frame.length=text.len();FieldValue::Value(super::DslValue::String(value))},
            V::IntrinsicBytes(bytes)=>{frame.kind=9;frame.length=bytes.len();FieldValue::Value(super::DslValue::Bytes(control.allocate_vec(bytes.len())?))},
            V::IntrinsicArray(length)=>{frame.kind=10;frame.length=length;FieldValue::Value(super::DslValue::Array(control.allocate_vec(length)?))},
            V::IntrinsicObject(length)=>{frame.kind=11;frame.length=length;FieldValue::Value(super::DslValue::Object(control.allocate_vec(length)?))},
        };Ok(frame)
    }
    /// ⛽️ Uses the same cumulative control while moving at most one UTF-8 scalar or field per unit.
    pub fn step<T:FieldProjectionSource+?Sized>(&mut self,source:&T,maximum_units:usize,control:&mut NativeEncodeControl<'_>)->Result<Option<FieldValue>,ValueError>{
        if maximum_units==0{return Ok(None)}
        if self.source_identity!=source.projection_identity(){return Err(projection_path_error())}
        if self.phase==2{return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,"retained field projection was already transferred"))}
        for _ in 0..maximum_units{
            control.checkpoint()?;
            if self.phase==0{self.frames=control.allocate_vec(65)?;self.path=control.allocate_vec(64)?;self.phase=1;}
            else if self.enter{if self.frames.len()>=65{return Err(ValueError::new(semio_framework_value::ValueRefusalKind::DepthLimit,"retained field projection exceeds depth limit"))}let frame=Self::frame(source.projection_view(&self.path)?,control)?;self.frames.push(frame);self.enter=false;}
            else{
                let frame=self.frames.last_mut().ok_or_else(projection_path_error)?;
                if matches!(frame.kind,1|8)&&frame.position<frame.length{
                    let text=match source.projection_view(&self.path)?{FieldProjectionView::Text(value)|FieldProjectionView::IntrinsicText(value)=>value,_=>return Err(projection_path_error())};if text.len()!=frame.length||!text.is_char_boundary(frame.position){return Err(projection_path_error())}let character=text[frame.position..].chars().next().ok_or_else(projection_path_error)?;let value=match &mut frame.value{FieldValue::Text(value)|FieldValue::Value(super::DslValue::String(value))=>value,_=>return Err(projection_path_error())};value.push(character);frame.position+=character.len_utf8();
                }else if frame.kind==14&&frame.position<frame.length{
                    let text=match source.projection_view(&self.path)?{FieldProjectionView::IntrinsicTextSource(value)=>value.as_indexed().ok_or_else(projection_path_error)?,_=>return Err(projection_path_error())};
                    if text.len()!=frame.length||Some(text.identity())!=frame.indexed_identity{return Err(projection_path_error())}
                    control.step()?;
                    let byte=text.byte_at(frame.position)?.ok_or_else(projection_path_error)?;
                    if frame.utf8_len==0{frame.utf8_need=match byte{0..=0x7f=>1,0xc2..=0xdf=>2,0xe0..=0xef=>3,0xf0..=0xf4=>4,_=>return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"invalid indexed UTF-8"))};}
                    else if !(0x80..=0xbf).contains(&byte){return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"invalid indexed UTF-8"))}
                    frame.utf8[frame.utf8_len as usize]=byte;frame.utf8_len+=1;frame.position+=1;
                    if frame.utf8_len==frame.utf8_need{let text=std::str::from_utf8(&frame.utf8[..frame.utf8_len as usize]).map_err(|_|ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"invalid indexed UTF-8"))?;let value=match &mut frame.value{FieldValue::Value(super::DslValue::String(value))=>value,_=>return Err(projection_path_error())};if value.capacity()-value.len()<text.len(){return Err(projection_path_error())}value.push_str(text);frame.utf8_len=0;frame.utf8_need=0;}
                    if frame.position==frame.length&&frame.utf8_len!=0{return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"incomplete indexed UTF-8"))}
                    self.position+=1;continue;
                }else if matches!(frame.kind,2|9)&&frame.position<frame.length{
                    let bytes=match source.projection_view(&self.path)?{FieldProjectionView::Bytes(value)|FieldProjectionView::IntrinsicBytes(value)=>value,_=>return Err(projection_path_error())};if bytes.len()!=frame.length{return Err(projection_path_error())}match &mut frame.value{FieldValue::Bytes64(value)=>{if !value.reserve_encoded_backing(control)?{value.push_reserved_byte(bytes[frame.position])?;frame.position+=1;}},FieldValue::Value(super::DslValue::Bytes(value))=>{value.push(bytes[frame.position]);frame.position+=1;},_=>return Err(projection_path_error())};
                }else if matches!(frame.kind,7|11|13)&&frame.next<frame.length{
                    let text=source.projection_key(&self.path,frame.next)?;
                    if frame.key.is_none(){control.charge(text.len())?;let mut key=String::new();key.try_reserve_exact(text.len()).map_err(|_|ValueError::new(semio_framework_value::ValueRefusalKind::AllocationFailed,"retained field key allocation failed"))?;frame.key=Some(key);frame.key_length=text.len();frame.position=0;}
                    else if frame.position<frame.key_length{if text.len()!=frame.key_length||!text.is_char_boundary(frame.position){return Err(projection_path_error())}let character=text[frame.position..].chars().next().ok_or_else(projection_path_error)?;frame.key.as_mut().unwrap().push(character);frame.position+=character.len_utf8();}
                    else{if self.path.len()>=64{return Err(ValueError::new(semio_framework_value::ValueRefusalKind::DepthLimit,"retained field projection exceeds depth limit"))}self.path.push(frame.next);self.enter=true;}
                }else if matches!(frame.kind,3..=7|10|12)&&frame.next<frame.length{if self.path.len()>=64{return Err(ValueError::new(semio_framework_value::ValueRefusalKind::DepthLimit,"retained field projection exceeds depth limit"))}self.path.push(frame.next);self.enter=true;}
                else{
                    let value=self.frames.pop().unwrap().value;
                    if let Some(parent)=self.frames.last_mut(){match &mut parent.value{
                        FieldValue::Record(record)=>{let id=parent.ids[parent.next];if record.fields.contains_key(&id){self.fault_value=Some(value);return Err(projection_path_error())}record.fields.insert(id,value);},
                        FieldValue::List(items)|FieldValue::Tuple(items)=>items.push(value),
                        FieldValue::Map(items)=>{let Some(key)=parent.key.take()else{self.fault_value=Some(value);return Err(projection_path_error())};items.push((key,value));},
                        FieldValue::Statements(items)=>{let FieldValue::Record(record)=value else{self.fault_value=Some(value);return Err(projection_path_error())};let Some(key)=parent.key.take()else{self.fault_value=Some(FieldValue::Record(record));return Err(projection_path_error())};items.push((key,record));},
                        FieldValue::Wire(wire)=>{
                            if parent.next==8{let FieldValue::Value(properties)=value else{self.fault_value=Some(value);return Err(projection_path_error())};wire.properties=properties;}
                            else{let text=match value{FieldValue::Text(text)=>Some(text),FieldValue::Absent=>None,value=>{self.fault_value=Some(value);return Err(projection_path_error())}};match parent.next{0=>wire.from.id=text.ok_or_else(projection_path_error)?,1=>wire.from.kind=text,2=>wire.from.port=text,3=>if let Some((_,to))=&mut wire.edge{to.id=text.ok_or_else(projection_path_error)?},4=>if let Some((_,to))=&mut wire.edge{to.kind=text},5=>if let Some((_,to))=&mut wire.edge{to.port=text},6=>wire.edge_label.id=text,7=>wire.edge_label.kind=text,_=>return Err(projection_path_error())}}
                        },
                        FieldValue::Block(inner)=>**inner=value,
                        FieldValue::Value(super::DslValue::Array(items))=>{let FieldValue::Value(value)=value else{self.fault_value=Some(value);return Err(projection_path_error())};items.push(value);},
                        FieldValue::Value(super::DslValue::Object(items))=>{let FieldValue::Value(value)=value else{self.fault_value=Some(value);return Err(projection_path_error())};let Some(key)=parent.key.take()else{self.fault_value=Some(FieldValue::Value(value));return Err(projection_path_error())};items.push((key,value));},
                        _=>{self.fault_value=Some(value);return Err(projection_path_error())},
                    }parent.next+=1;self.path.pop();}
                    else{self.complete=Some(value);self.phase=2;self.position+=1;control.step()?;return Ok(self.complete.take())}
                }
            }
            self.position+=1;control.step()?;
        }Ok(None)
    }
}
#[doc(hidden)]pub struct ProjectionOwned{frames:Vec<FieldProjectionFrame>,path:Vec<usize>,complete:Option<FieldValue>,fault_value:Option<FieldValue>}
semio_framework_value::artifact_retire_struct!(ProjectionOwned{frames,path,complete,fault_value});
impl semio_framework_value::retirement::RetireOwned for RetainedFieldProjection{
    type RetirementCursor=<ProjectionOwned as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
    fn retirement_seed(self)->Self::RetirementCursor{let Self{frames,path,complete,fault_value,..}=self;semio_framework_value::retirement::RetireOwned::retirement_seed(ProjectionOwned{frames,path,complete,fault_value})}
    fn controlled_retirement_supported()->bool{<ProjectionOwned as semio_framework_value::retirement::RetireOwned>::controlled_retirement_supported()}
}

pub use semio_framework_dsl_record_ownership::retirement::retire_field;

/// 🛡️ Holds intermediate fields until the complete record is committed.
pub struct EncodedRecord{record:Option<RecordValue>}
impl EncodedRecord{
    /// 🎙️ Retains a producer-admitted complete record across physical output failures.
    pub fn from_record(record:RecordValue)->Self{Self{record:Some(record)}}
    /// 📹️ Borrows the guarded record without materializing another field graph.
    pub fn as_record(&self)->&RecordValue{self.record.as_ref().unwrap()}
    /// 📦️ Admits the complete concrete record slot buffer before allocation.
    pub fn new(count:usize,control:&mut NativeEncodeControl<'_>)->Result<Self,ValueError>{let fields=RecordFields::from_empty_slots(control.allocate_vec(count)?);Ok(Self{record:Some(RecordValue{fields})})}
    /// 📥️ Publishes a completed explicit field into this guarded record.
    pub fn insert(&mut self,id:u16,value:FieldValue)->Result<(),ValueError>{let record=self.record.as_mut().unwrap();if !record.fields.contains_key(&id)&&record.fields.len()==record.fields.capacity(){retire_field(value);return Err(ValueError::new(semio_framework_value::ValueRefusalKind::InvariantViolated,"native record exceeds admitted slots"));}if let Some(previous)=record.fields.insert(id,value){retire_field(previous);}Ok(())}
    /// 📤️ Transfers the fully constructed record to its physical encoder.
    pub fn take(mut self)->RecordValue{self.record.take().unwrap()}
}
impl Drop for EncodedRecord{fn drop(&mut self){if let Some(record)=self.record.take(){for value in record.fields.into_values(){retire_field(value);}}}}

/// 📋️ Projects a borrowed collection with its exact item workload and partial-field retirement.
pub fn project_list<T:DslField,C:super::DslSequenceView<T>+?Sized>(values:&C,control:&mut NativeEncodeControl<'_>)->Result<Vec<FieldValue>,ValueError>{
    control.scoped_stage(|control|{control.begin_stage(values.field_items().len())?;let mut output=super::__rt::DecodedFieldOwner::new(control.allocate_vec(values.field_items().len())?,|items:Vec<FieldValue>|{for item in items{retire_field(item);}});for value in values.field_items(){output.as_mut().push(control.scoped_stage(|control|{control.begin_stage(0)?;value.to_value_controlled(control)})?);control.step()?;}Ok(output.take())})
}

/// 🗺️ Projects literal map keys and their typed values before materializing the physical map.
pub fn project_map<T:DslField>(values:&std::collections::BTreeMap<String,T>,control:&mut NativeEncodeControl<'_>)->Result<FieldValue,ValueError>{project_entries(values.len(),values.iter(),control)}

/// ⛔️ Projects ordered literal entries of any map owner under the same exact workload and partial-field retirement; an empty map owns nothing and completes without a checkpoint.
pub fn project_entries<'a,T:DslField+'a>(length:usize,values:impl Iterator<Item=(&'a String,&'a T)>,control:&mut NativeEncodeControl<'_>)->Result<FieldValue,ValueError>{
    project_keyed_entries(length, values, control, |key, control| control.copy_text(key))
}

/// 🧵️ Projects literal keys under their original storage owner and guards all completed fields.
pub(super) fn project_keyed_entries<'a, K: 'a, T: DslField + 'a>(
    length: usize,
    values: impl Iterator<Item = (&'a K, &'a T)>,
    control: &mut NativeEncodeControl<'_>,
    mut copy_key: impl FnMut(&K, &mut NativeEncodeControl<'_>) -> Result<String, ValueError>,
) -> Result<FieldValue, ValueError> {
    if length == 0 {
        return Ok(FieldValue::Map(Vec::new()));
    }
    control.scoped_stage(|control| {
        control.begin_stage(length)?;
        let mut output = super::__rt::DecodedFieldOwner::new(control.allocate_vec(length)?, |items: Vec<(String, FieldValue)>| {
            for (_, value) in items {
                retire_field(value);
            }
        });
        for (key, value) in values {
            let key = copy_key(key, control)?;
            let value = control.scoped_stage(|control| {
                control.begin_stage(0)?;
                value.to_value_controlled(control)
            })?;
            output.as_mut().push((key, value));
            control.step()?;
        }
        Ok(FieldValue::Map(output.take()))
    })
}

/// 🧾️ Projects tagged records with literal owner keywords and known collection progress.
pub fn project_statements<T:DslVariants,C:super::DslSequenceView<T>+?Sized>(values:&C,control:&mut NativeEncodeControl<'_>)->Result<FieldValue,ValueError>{
    control.scoped_stage(|control|{control.begin_stage(values.field_items().len())?;let mut output=super::__rt::DecodedFieldOwner::new(control.allocate_vec(values.field_items().len())?,|items:Vec<(String,RecordValue)>|{for(_,record)in items{for value in record.fields.into_values(){retire_field(value);}}});for value in values.field_items(){output.as_mut().push(control.scoped_stage(|control|{control.begin_stage(0)?;value.to_named_record_controlled(control)})?);control.step()?;}Ok(FieldValue::Statements(output.take()))})
}

/// 🫳️ Borrows a declared original operation variant without owning a Record payload mirror.
pub struct VariantProjection<'a,T:crate::BorrowedDslVariants>{source:&'a T}
impl<'a,T:crate::BorrowedDslVariants> VariantProjection<'a,T>{
    /// 🎯️ Keeps the exact original variant immutable through canonical emission.
    pub fn new(source:&'a T)->Self{Self{source}}
}
impl<T:crate::BorrowedDslVariants> FieldProjectionSource for VariantProjection<'_,T>{
    fn projection_view(&self,path:&[usize])->Result<FieldProjectionView<'_>,ValueError>{self.source.projected_borrowed_variant_view(path)}
    fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{self.source.projected_borrowed_variant_key(path,index)}
}
