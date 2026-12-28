use super::*;
use semio_framework_dsl_record::{BorrowedFieldSpec as F, RecordLayout};
use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};

#[path="../../../../../../🌱️value/📝️text/📦️paged/🧪️tests/native-rig.rs"]
#[allow(dead_code)]
pub(crate) mod staged_rig;

thread_local!{static BANK:std::cell::RefCell<EffectBank>=std::cell::RefCell::new(EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<40,maximum_capacity_bytes:1<<40,maximum_release_bytes:1<<40,maximum_depth:1<<10},1<<50)));}
/// 🪙️ The finite Source stock a normal cursor turn is funded from.
pub(crate) fn stock()->RetainedCloneGrant{BANK.with(|bank|bank.borrow().wallet().remaining())}
/// 🧵️ Runs one cursor turn inside a real original action and returns its result with the heap its operation alone requested and released.
pub(crate) fn turn<T>(grant:RetainedCloneGrant,call:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->(T,usize,usize){
 BANK.with(|bank|{
  let mut bank=bank.borrow_mut();let units=bank.wallet().remaining_work();let mut heap=(0,0);
  let poll=bank.run(grant,units,|effect|{let before=effect.performed_work();let(result,requests,releases)=semio_framework_trace_memory_testing::observe_backing(||call(&mut *effect));heap=(requests,releases);RetainedWorkPoll::Complete(RetainedWorkOutcome::<T,()>{result:Ok(result),work:effect.performed_work()-before})}).0;
  assert_ne!(bank.take_admitted(),Some(false));
  match poll{RetainedWorkPoll::Complete(done)=>(done.result.unwrap_or_else(|()|unreachable!("a cursor turn reports no failure of its own")),heap.0,heap.1),RetainedWorkPoll::Pending{..}=>unreachable!("a synchronous cursor turn completes in its own original action")}
 })
}

/// 📨️ The owned wire records its identity projection before publishing the original Source.
#[test]
fn owned_pack_wire_projects_and_closes_during_source_admission() {
    #[derive(semio_framework_value::RetireOwned)]
    struct OwnedText { title: String }

    impl FieldProjectionSource for OwnedText {
        fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> {
            if path.is_empty() { Ok(V::IntrinsicText(&self.title)) } else { Err(invalid("unexpected original text path")) }
        }
    }

    fn drive<T>(policy: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> (T, usize, usize) {
        turn(policy, |effect| {
            let mut output = None;
            let mut run = Some(run);
            let source = effect.work_source_turn();
            semio_framework_value::retained_clone::with_original_invocation(source, effect, &mut |effect| {
                output = Some(run.take().unwrap()(effect));
            }).unwrap();
            output.unwrap()
        })
    }

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📨️wire/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let title = fixture["source"]["title"].as_str().unwrap();
    let field_id = fixture["fieldId"].as_u64().unwrap() as u16;
    let mut allow = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(4096, &mut allow);
    let value = semio_framework_value::DslValue::String(title.to_owned());
    let expected = semio_framework_pack_record_encode::encode_value_record_body_controlled(field_id, &value, &Default::default(), &mut control).unwrap();
    let policy = grant(1 << 20, 1 << 20);
    let bucket_events=BUCKET_ROWS+2*(BUCKET_ROWS*size_of::<Bucket>()).div_ceil(4096)+1;
    let wire_polls=1024+3*bucket_events;
    for stop in (0..18).map(Some).chain([None]) {
        let original = OwnedText { title: title.to_owned() };
        let pointer = original.title.as_ptr();
        let mut writer = OwnedProjectedPackWireCursor::new(original, field_id);
        let mut ready = None;
        for poll in 0..wire_polls {
            if stop == Some(poll) { break; }
            let (step, birth, release) = drive(policy, |effect| writer.advance(effect));
            let step = step.unwrap_or_else(|error| panic!("poll {poll}: {error:?}"));
            assert_eq!((birth, release), (step.progress.retained_capacity_bytes, step.progress.released_bytes));
            if step.ready.is_some() { ready = step.ready; break; }
        }
        if stop.is_some() {
            for _ in 0..wire_polls {
                if writer.terminal_is_empty() { break; }
                let (step, birth, release) = drive(policy, |effect| writer.close_step(effect));
                let receipt = step.unwrap_or_else(|error| panic!("close after {stop:?}: {error:?}")).progress();
                assert_eq!((birth, release), (receipt.retained_capacity_bytes, receipt.released_bytes));
            }
            assert!(ready.is_none());
        } else {
            let ready = ready.expect("owned Pack writer must answer");
            assert_eq!(ready.source.title.as_ptr(), pointer);
            assert_eq!(ready.wire.to_vec_owner(), expected);
        }
        assert!(writer.terminal_is_empty(), "owned Pack writer retained custody after {stop:?}");
    }
}

static REFERENCE_FIELDS: [F; 4] = [F::new(4,"subset",B::Text),F::new(1,"id",B::Text),F::new(3,"standard",B::Text),F::new(2,"kind",B::Text)];
fn reference_spec() -> BorrowedRecordSpec { BorrowedRecordSpec { keyword: None, layout: RecordLayout::Inline, fields: &REFERENCE_FIELDS } }
fn float_shape() -> B { B::Float }
fn reference_shape() -> B { B::Record(reference_spec) }
static ROOT_FIELDS: [F; 3] = [F::new(2,"target",B::Block(reference_shape)),F::new(1,"local",B::Text),F::new(3,"points",B::List(float_shape))];
static TABLE_ROW_FIELDS: [F;4]=[F::new(3,"visible",B::Bool),F::new(1,"text",B::Text),F::new(2,"optional",B::Float),F::new(4,"tuple",B::Tuple(float_shape,Some(2)))];
fn table_row_spec()->BorrowedRecordSpec{BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&TABLE_ROW_FIELDS}}
static TABLE_FIELDS:[F;1]=[F::new(1,"rows",B::Table(table_row_spec))];
static LONG_FIELDS: [F; 6] = [F::new(1,"first",B::Text),F::new(2,"again",B::Text),F::new(3,"inline",B::Text),F::new(4,"index",B::UInt),F::new(5,"signed",B::Int),F::new(6,"absent",B::UInt)];
fn text_shape()->B{B::Text}
static MAP_FIELDS:[F;1]=[F::new(1,"map",B::Map(text_shape))];
static STMT_ROW:[F;1]=[F::new(0,"value",B::Text)];
fn stmt_row()->BorrowedRecordSpec{BorrowedRecordSpec{keyword:Some("put"),layout:RecordLayout::Inline,fields:&STMT_ROW}}
static VARIANTS:[(&str,fn()->BorrowedRecordSpec);1]=[("put",stmt_row)];
static STMT_FIELDS:[F;1]=[F::new(1,"statements",B::Statements(&VARIANTS))];
static WIRE_FIELDS:[F;1]=[F::new(1,"wire",B::Wire)];

#[test]
fn borrowed_projected_pack_original_expression_ast_matches_independent_corpus_and_cancellation(){
 use semio_framework_dsl_record::{ExprValue as E,ExprOp};
 fn expression(node:&serde_json::Value)->E{match node[0].as_str().unwrap(){"num"=>E::Num(node[1].as_f64().unwrap()),"var"=>E::Var(node[1].as_str().unwrap().into()),"neg"=>E::Neg(Box::new(expression(&node[1]))),"binary"=>E::Binary(match node[1].as_str().unwrap(){"add"=>ExprOp::Add,"sub"=>ExprOp::Sub,"mul"=>ExprOp::Mul,_=>ExprOp::Div},Box::new(expression(&node[2])),Box::new(expression(&node[3]))),"call"=>E::Call(node[1].as_str().unwrap().into(),node[2].as_array().unwrap().iter().map(expression).collect()),_=>panic!("expression fixture")}}
 struct Source(E);
 impl FieldProjectionSource for Source{fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[1])),[0]=>Ok(V::Expr(&self.0)),_=>Err(invalid("original expression field path"))}}}
 static FIELDS:[F;1]=[F::new(1,"formula",B::Expr)];let spec=BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&FIELDS};let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🧮️expression/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){let source=Source(expression(&row["ast"]));let expected:Vec<u8>=row["bodyHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();let mut cursor=BorrowedProjectedPackCursor::default();let mut output=[0;1];let mut actual=Vec::new();for _ in 0..1000000{let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:cursor.next_minimum_copy_bytes(),maximum_capacity_bytes:cursor.next_capacity_byte_demand().unwrap(),maximum_release_bytes:0,maximum_depth:cursor.next_advance_depth_demand().unwrap()};let(step,birth,free)=turn(grant,|effect|cursor.advance(&source,spec,&mut output,effect).unwrap());assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert!(step.progress.fits(grant));actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}let complete=cursor.is_complete();close(&mut cursor);assert!(complete);assert_eq!(actual,expected,"{}",row["text"]);assert_eq!(semio_framework_dsl_record::print_expr(&source.0),row["text"].as_str().unwrap());for stop in fixture["cancelNodes"].as_array().unwrap(){let mut cursor=BorrowedProjectedPackCursor::default();for _ in 0..stop.as_u64().unwrap(){let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:0,maximum_depth:128};if turn(grant,|effect|cursor.advance(&source,spec,&mut output,effect)).0.unwrap().complete{break;}}close(&mut cursor);}}
}

#[test]
fn borrowed_projected_pack_standard_map_statements_wire_match_portable_oracle(){
 struct Source<'a>(&'a serde_json::Value);
 impl FieldProjectionSource for Source<'_>{
  fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{if path.is_empty(){return Ok(V::Record(&[1]));}if path[0]!=0{return Err(invalid("branch ordinal"));}let row=self.0;let tail=&path[1..];Ok(match row["kind"].as_str().unwrap(){
   "map"=>if tail.is_empty(){V::Map(row["pairs"].as_array().unwrap().len())}else{row["pairs"][tail[0]][1].as_str().map_or(V::Absent,V::Text)},
   "statements"=>if tail.is_empty(){V::Statements(row["values"].as_array().unwrap().len())}else if tail.len()==1{V::Record(&[0])}else{V::Text(row["values"][tail[0]].as_str().unwrap())},
   "wire"=>if tail.is_empty(){V::Wire(Some(row["directed"].as_bool().unwrap()))}else if tail[0]==8{V::IntrinsicNull}else{row["slots"][tail[0]].as_str().map_or(V::Absent,V::Text)},_=>return Err(invalid("branch kind"))})}
  fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{if path!=[0]{return Err(invalid("branch key path"));}Ok(if self.0["kind"]=="map"{self.0["pairs"][index][0].as_str().unwrap()}else{self.0["keyword"].as_str().unwrap()})}
 }
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🧩️branches/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){let source=Source(row);let fields=match row["kind"].as_str().unwrap(){"map"=>&MAP_FIELDS,"statements"=>&STMT_FIELDS,_=>&WIRE_FIELDS};let spec=BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields};let mut cursor=BorrowedProjectedPackCursor::default();let mut output=[0;1];let mut actual=Vec::new();
  for _ in 0..20000{let capacity=cursor.next_capacity_byte_demand().unwrap();let(step,birth,free)=turn(grant(capacity,0),|effect|cursor.advance(&source,spec,&mut output,effect).unwrap());assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}
  let complete=cursor.is_complete();close(&mut cursor);assert!(complete);assert_eq!(actual,expected(row["expectedHex"].as_str().unwrap()));
 }
}

#[test]
fn borrowed_projected_pack_native_paged_key_and_text_cross_unicode_pages(){
 use semio_framework_value_paged_text::paged_text::{PagedText, TextReadSource};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🌿️native-text/🔣️.json")).unwrap();let marker=fixture["scalar"].as_str().unwrap().as_bytes();let split=fixture["split"].as_u64().unwrap()as usize;let length=fixture["bytes"].as_u64().unwrap()as usize;
 struct Bytes<'a>{marker:&'a[u8],split:usize,length:usize}impl TextReadSource for Bytes<'_>{fn byte_len(&self)->usize{self.length}fn byte_at(&self,index:usize)->Option<u8>{if index>=self.length{None}else if index>=self.split&&index<self.split+self.marker.len(){Some(self.marker[index-self.split])}else{Some(b'x')}}}
 struct Source{value:PagedText<8194>}impl FieldProjectionSource for Source{fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{Ok(match path{[]=>V::Record(&[1]),[0]=>V::Map(1),[0,0]=>V::TextSource(self.value.read_view()?),_=>return Err(invalid("native text path"))})}fn projection_key_view(&self,path:&[usize],index:usize)->Result<TextReadView<'_>,ValueError>{if path!=[0]||index!=0{return Err(invalid("native key path"));}self.value.read_view()}}
 let original=staged_rig::source(String::from_utf8((0..length).map(|index|Bytes{marker,split,length}.byte_at(index).unwrap()).collect()).unwrap());let bind=staged_rig::encoder::projection_work(original.borrow()).unwrap();let mut bank=staged_rig::EncodeBank::new(staged_rig::Stock::for_outputs::<8194>(&[(length,bind)],65536,64).unwrap(),false);let value=bank.run(65536,64,|turn,control|staged_rig::encode_success::<_,8194>(&original,control,turn,length,"","")).unwrap();bank.finish();staged_rig::close_source(original);let source=Source{value};assert!(source.value.read_view().unwrap().contiguous().is_none());let backing=source.value.allocated_bytes();
 let spec=BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&MAP_FIELDS};let mut cursor=BorrowedProjectedPackCursor::default();let mut output=[0;1];let mut actual=Vec::new();
 for _ in 0..100000{let capacity=cursor.next_capacity_byte_demand().unwrap();let(step,birth,free)=turn(grant(capacity,0),|effect|cursor.advance(&source,spec,&mut output,effect).unwrap());assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}
 let complete=cursor.is_complete();close(&mut cursor);assert!(complete);let mut expected=vec![1,130,64];expected.extend((0..length).map(|index|Bytes{marker,split,length}.byte_at(index).unwrap()));expected.extend(self::expected(fixture["bodyHex"].as_str().unwrap()));assert_eq!(actual,expected);assert_eq!(source.value.allocated_bytes(),backing);
 assert_eq!(staged_rig::close_text(source.value),backing);
}

struct Node { value: Kind, ids: &'static [u16] }
enum Kind { Block(Box<Node>), Record(Vec<Node>), List(Vec<Node>,bool), Text(String), Bool(bool), Float(f64), Int(i64), UInt(u64), Absent }
impl Node {
    fn parse(value: &serde_json::Value) -> Self {
        let mut ids = &[][..];
        let value = match value["kind"].as_str().unwrap() {
            "block" => Kind::Block(Box::new(Self::parse(&value["items"][0]))),
            "record" => { let fields = value["fields"].as_array().unwrap(); let words: Vec<_> = fields.iter().map(|row|row["id"].as_u64().unwrap() as u16).collect(); ids = match words.as_slice() { [2,1,3]=>&[2,1,3], [4,1,3,2]=>&[4,1,3,2], []=>&[], [1,2,3,4,5,6]=>&[1,2,3,4,5,6], [1]=>&[1], [3,1,2,4]=>&[3,1,2,4], _=>panic!("neutral Record IDs lack authored static authority") }; Kind::Record(fields.iter().map(|row|Self::parse(&row["node"])).collect()) },
            "text" => Kind::Text(value["value"].as_str().unwrap().repeat(value["repeat"].as_u64().unwrap_or(1) as usize)),
            "bool" => Kind::Bool(value["value"].as_bool().unwrap()),
            "float" => Kind::Float(f64::from_bits(u64::from_str_radix(value["bits"].as_str().unwrap(),16).unwrap())),
            "int" => Kind::Int(value["value"].as_i64().unwrap()),
            "uint" => Kind::UInt(value["value"].as_u64().unwrap()),
            "absent" => Kind::Absent,
            kind => Kind::List(value["items"].as_array().unwrap().iter().map(Self::parse).collect(),kind=="tuple"),
        };
        Self { value, ids }
    }
    fn at(&self,path:&[usize]) -> Result<&Self,ValueError> {
        let Some((head,tail))=path.split_first() else { return Ok(self) };
        match &self.value { Kind::Block(inner) if *head==0 => inner.at(tail), Kind::Record(items)|Kind::List(items,_) => items.get(*head).ok_or_else(||invalid("neutral original ordinal changed"))?.at(tail), _ => Err(invalid("neutral scalar has no child")) }
    }
}
impl FieldProjectionSource for Node {
    fn projection_view(&self,path:&[usize]) -> Result<V<'_>,ValueError> {
        let node = self.at(path)?;
        Ok(match &node.value { Kind::Block(_) => V::Block, Kind::Record(_) => V::Record(node.ids), Kind::List(items,true) => V::Tuple(items.len()), Kind::List(items,false) => V::List(items.len()), Kind::Text(text) => V::Text(text), Kind::Bool(value) => V::Bool(*value), Kind::Float(value) => V::Float(*value), Kind::Int(value) => V::Int(*value), Kind::UInt(value) => V::UInt(*value), Kind::Absent => V::Absent })
    }
}

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap() }
fn expected(value:&str) -> Vec<u8> { value.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect() }
fn grant(capacity:usize,release:usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:64 } }
fn close(cursor:&mut BorrowedProjectedPackCursor) {
    for _ in 0..20000 {
        let required=cursor.next_close_byte_demand().unwrap();
        if required != 0 {
            let (step,birth,free)=turn(grant(0,required-1),|effect|cursor.close(effect).unwrap());
            assert_eq!((birth,free),(0,0)); assert_eq!(step.progress,Default::default()); assert_eq!(cursor.next_close_byte_demand().unwrap(),required);
        }
        let (step,birth,free)=turn(grant(0,required),|effect|cursor.close(effect).unwrap());
        assert_eq!(birth,0); assert_eq!(free,step.progress.released_bytes); assert!(step.progress.fits(grant(0,required)));
        if step.complete { assert!(cursor.terminal_is_empty()); return; }
    }
    panic!("original Pack symbol owners did not reach bounded terminal close");
}

#[test]
fn native_chunked_intrinsic_text_matches_the_reference_record_encoder() {
    use semio_framework_value::paged::Utf8Text;

    struct Chunks(Vec<String>);
    impl Utf8Text for Chunks {
        fn text_bytes(&self) -> usize { self.0.iter().map(String::len).sum() }
        fn text_chunk_count(&self) -> usize { self.0.len() }
        fn text_chunk(&self, index: usize) -> Option<&str> { self.0.get(index).map(String::as_str) }
    }
    struct Source(Chunks);
    impl FieldProjectionSource for Source {
        fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> {
            match path {
                [] => Ok(V::Record(&[1])),
                [0] => Ok(V::intrinsic_native_text(&self.0)),
                _ => Err(invalid("native intrinsic text path")),
            }
        }
    }
    static FIELDS: [F; 1] = [F::new(1, "document", B::Value)];
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🌧️native-chunks/🔣️.json")).unwrap();
    let spec = BorrowedRecordSpec { keyword: None, layout: RecordLayout::Inline, fields: &FIELDS };
    for row in fixture["cases"].as_array().unwrap() {
        let chunks = row["chunks"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let source = Source(Chunks(chunks));
        let text = row["text"].as_str().unwrap();
        let mut allow = |_| true;
        let mut control = NativeEncodeControl::new(1 << 20, &mut allow);
        let value = semio_framework_value::DslValue::String(text.to_owned());
        let expected = semio_framework_pack_record_encode::encode_value_record_body_controlled(1, &value, &Default::default(), &mut control).unwrap();
        for width in fixture["windows"].as_array().unwrap() {
            let mut cursor = BorrowedProjectedPackCursor::default();
            let mut output = [0; 64];
            let mut actual = Vec::new();
            for _ in 0..20000 {
                let capacity = cursor.next_capacity_byte_demand().unwrap();
                let (step, allocated, released) = turn(grant(capacity, 0), |effect| cursor.advance(&source, spec, &mut output[..width.as_u64().unwrap() as usize], effect).unwrap());
                assert_eq!((allocated, released), (step.progress.retained_capacity_bytes, 0));
                actual.extend_from_slice(&output[..step.written_bytes]);
                if step.complete { break; }
            }
            let complete = cursor.is_complete();
            close(&mut cursor);
            assert!(complete);
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn authored_paged_utf8_projects_canonical_symbols_and_inline_text() {
    use semio_framework_dsl_record::DslField;
    use semio_framework_pack_record_encode::BorrowedProjectedPackOperation;
    use semio_framework_replication_codec::io::binary::operation_bytes::OperationByteOutput;
    use semio_framework_value::paged::PagedUtf8;

    struct Sink { bytes: [u8; 4096], len: usize }
    impl OperationByteOutput for Sink {
        fn write_bytes(&mut self, bytes: &[u8], _: &mut NativeEncodeControl<'_>) -> Result<(), semio_framework_pack_error::PackRefusal> {
            let end = self.len + bytes.len();
            self.bytes[self.len..end].copy_from_slice(bytes);
            self.len = end;
            Ok(())
        }
    }

    struct Source([PagedUtf8<4096>; 4]);
    impl FieldProjectionSource for Source {
        fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> {
            match path {
                [] => Ok(V::Record(&[1, 2, 3, 4])),
                [field, rest @ ..] => DslField::projection_view(self.0.get(*field).ok_or_else(|| invalid("field ordinal"))?, rest),
            }
        }
    }

    static FIELDS: [F; 4] = [F::new(1, "first", B::Text), F::new(2, "again", B::Text), F::new(3, "unique", B::Text), F::new(4, "empty", B::Text)];
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧩️paged-utf8/🔣️.json")).unwrap();
    let prefix = law["prefix"]["text"].as_str().unwrap().repeat(law["prefix"]["repeat"].as_u64().unwrap() as usize);
    let chunks = |key: &str| std::iter::once(prefix.clone()).chain(law[key].as_array().unwrap().iter().map(|part| part.as_str().unwrap().to_owned())).collect::<Vec<_>>();
    let shared = chunks("shared");
    let unique = chunks("unique");
    let original = |parts: Vec<String>| {
        let len = parts.iter().map(String::len).sum();
        PagedUtf8::from_retained_chunks(PagedList::try_from_iter(std::iter::once(String::new()).chain(parts)).unwrap(), len).unwrap()
    };
    let mut oracle = expected(law["symbolPrefixHex"].as_str().unwrap());
    oracle.extend(shared.concat().as_bytes());
    oracle.extend(expected(law["fieldPrefixHex"].as_str().unwrap()));
    oracle.extend(unique.concat().as_bytes());
    oracle.extend(expected(law["fieldSuffixHex"].as_str().unwrap()));
    let source = Source([original(shared.clone()), PagedUtf8::try_from_str(&shared.concat()).unwrap(), original(unique), PagedUtf8::new()]);
    let spec = BorrowedRecordSpec { keyword: None, layout: RecordLayout::Inline, fields: &FIELDS };
    let (projected, birth, released) = semio_framework_trace_memory_testing::observe_backing(|| FieldProjectionSource::projection_view(&source, &[0]));
    assert_eq!((birth, released), (0, 0));
    let V::TextSource(text) = projected.unwrap() else { panic!("authored text does not own a borrowed chunk view") };
    assert!(text.contiguous().is_none());
    assert!(FieldProjectionSource::projection_view(&source, &[0, 0]).is_err());
    let mut reader = TextReadCursor::default();
    assert_eq!(reader.byte_step(text, 0).unwrap(), Poll::Pending);
    assert_eq!(reader.byte_step(text, 0).unwrap(), Poll::Ready(Some(b'x')));
    assert_eq!(reader.byte_step(text, prefix.len()).unwrap(), Poll::Pending);
    assert_eq!(reader.byte_step(text, prefix.len()).unwrap(), Poll::Ready(Some(shared[1].as_bytes()[0])));

    let mut sink = Sink { bytes: [0; 4096], len: 0 };
    let mut operation = BorrowedProjectedPackOperation::from_source(&source, spec);
    let mut allow = |_| true;
    let mut control = NativeEncodeControl::new(64 * 1024, &mut allow);
    assert_eq!(operation.write_body(&Default::default(), &mut sink, &mut control).unwrap(), oracle.len());
    assert_eq!(&sink.bytes[..sink.len], oracle.as_slice());
    let owned = operation.allocated_bytes();
    let mut retired = 0;
    for _ in 0..1024 {
        let ((progressed, _, released), birth, free) = turn(grant(0, 4096), |effect| operation.retire_one(effect).unwrap());
        assert_eq!((birth, free), (0, released));
        retired += released;
        if !progressed { break; }
    }
    assert_eq!(retired, owned);
    assert_eq!(operation.allocated_bytes(), 0);

    for window in law["outputWindows"].as_array().unwrap() {
        let mut cursor = BorrowedProjectedPackCursor::default();
        let mut output = [0; 64];
        let mut bytes = Vec::new();
        for _ in 0..16000 {
            let demand = cursor.next_capacity_byte_demand().unwrap();
            let policy = grant(demand, 0);
            let (result, birth, release) = turn(policy, |effect| cursor.advance(&source, spec, &mut output[..window.as_u64().unwrap() as usize], effect));
            let step = result.unwrap();
            assert!(step.progress.fits(policy));
            assert_eq!((birth, release), (step.progress.retained_capacity_bytes, 0));
            bytes.extend_from_slice(&output[..step.written_bytes]);
            if step.complete { break; }
        }
        assert!(cursor.is_complete());
        assert_eq!(bytes, oracle);
        close(&mut cursor);
    }
}

#[test]
fn paged_expression_symbol_comparison_resumes_with_its_original_byte() {
    use semio_framework_dsl_record::{DslField, ExprValue};
    use semio_framework_value::paged::PagedUtf8;

    struct Source { label: PagedUtf8<64>, expression: ExprValue }
    impl FieldProjectionSource for Source {
        fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> {
            match path {
                [] => Ok(V::Record(&[1, 2])),
                [0] => DslField::projection_view(&self.label, &[]),
                [1] => Ok(V::Expr(&self.expression)),
                _ => Err(invalid("expression field ordinal")),
            }
        }
    }

    static FIELDS: [F; 2] = [F::new(1, "label", B::Text), F::new(2, "expression", B::Expr)];
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧩️paged-utf8/🔣️.json")).unwrap();
    let row = &fixture["expression"];
    let name = row["name"].as_str().unwrap();
    let chunks = PagedList::try_from_iter(row["chunks"].as_array().unwrap().iter().map(|part| part.as_str().unwrap().to_owned())).unwrap();
    let source = Source { label: PagedUtf8::from_retained_chunks(chunks, name.len()).unwrap(), expression: ExprValue::Var(name.into()) };
    let spec = BorrowedRecordSpec { keyword: None, layout: RecordLayout::Inline, fields: &FIELDS };
    let mut cursor = BorrowedProjectedPackCursor::default();
    let mut bytes = Vec::new();
    let mut output = [0; 1];
    for _ in 0..1024 {
        let policy = RetainedCloneGrant {
            maximum_copy_bytes: cursor.next_minimum_copy_bytes(),
            maximum_depth: cursor.next_advance_depth_demand().unwrap(),
            ..grant(cursor.next_capacity_byte_demand().unwrap(), 0)
        };
        let (result, birth, free) = turn(policy, |effect| cursor.advance(&source, spec, &mut output, effect));
        let step = result.unwrap();
        assert!(step.progress.fits(policy));
        assert_eq!((birth, free), (step.progress.retained_capacity_bytes, 0));
        bytes.extend_from_slice(&output[..step.written_bytes]);
        if step.complete { break; }
    }
    assert!(cursor.is_complete());
    assert_eq!(bytes, expected(row["bodyHex"].as_str().unwrap()));
    close(&mut cursor);
}

#[test]
fn borrowed_projected_pack_cursor_matches_neutral_buffer_oracle_and_exact_physical_grants() {
    let corpus=fixture();
    for (index,row) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let source=Node::parse(row); let bytes=expected(corpus["expectedHex"][index].as_str().unwrap());
        let spec=BorrowedRecordSpec { keyword:None,layout:RecordLayout::Inline,fields:match index { 0=>&ROOT_FIELDS,1=>&[],2=>&LONG_FIELDS,_=>&TABLE_FIELDS } };
        for output_bytes in corpus["grants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as usize) {
            let (mut cursor,birth,free)=semio_framework_trace_memory_testing::observe_backing(BorrowedProjectedPackCursor::default); assert_eq!((birth,free),(0,0));
            let mut actual=Vec::new(); let mut complete=false; let mut output=[0;256];
            for _ in 0..20000 {
                let demand=cursor.next_capacity_byte_demand().unwrap();
                let (zero,birth,free)=turn(RetainedCloneGrant::default(),|effect|cursor.advance(&source,spec,&mut output[..output_bytes],effect).unwrap());
                assert_eq!(zero.progress,Default::default());assert_eq!((birth,free),(0,0));
                if demand!=0 {
                    let (denied,birth,free)=turn(grant(demand-1,0),|effect|cursor.advance(&source,spec,&mut output[..output_bytes],effect).unwrap());
                    assert_eq!(denied.progress,Default::default());assert_eq!((birth,free),(0,0));assert_eq!(cursor.next_capacity_byte_demand().unwrap(),demand);
                }
                let admitted=grant(demand,0);
                let (step,birth,free)=turn(admitted,|effect|cursor.advance(&source,spec,&mut output[..output_bytes],effect).unwrap());
                assert_eq!(birth,step.progress.retained_capacity_bytes);assert_eq!(free,0);assert!(step.progress.fits(admitted));assert!(step.written_bytes<=64 && step.written_bytes<=output_bytes);
                actual.extend_from_slice(&output[..step.written_bytes]);
                if step.complete { complete=true;break; }
            }
            assert!(complete && cursor.is_complete());assert_eq!(actual,bytes);close(&mut cursor);
            let (_,birth,free)=turn(stock(),|effect|drop(cursor));assert_eq!((birth,free),(0,0));
        }
        for stop in corpus["cancelStops"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as usize) {
            let mut cursor=BorrowedProjectedPackCursor::default();let mut output=[0;64];let mut actual=Vec::new();
            for _ in 0..stop { let demand=cursor.next_capacity_byte_demand().unwrap();let step=turn(grant(demand,0),|effect|cursor.advance(&source,spec,&mut output,effect)).0.unwrap();actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break} }
            assert!(bytes.starts_with(&actual));close(&mut cursor);
        }
    }
}

fn intrinsic_node(node:&serde_json::Value)->DslValue {
    match node["kind"].as_str().unwrap() {
        "null"=>DslValue::Null,
        "bool"=>DslValue::Bool(node["value"].as_bool().unwrap()),
        "int"=>DslValue::Number(Number::Int(node["value"].as_str().unwrap().parse().unwrap())),
        "uint"=>DslValue::Number(Number::UInt(node["value"].as_str().unwrap().parse().unwrap())),
        "float"=>DslValue::Number(Number::Float(f64::from_bits(u64::from_str_radix(node["bits"].as_str().unwrap(),16).unwrap()))),
        "text"=>DslValue::String(node["value"].as_str().unwrap().into()),
        "bytes"=>DslValue::Bytes(node["value"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect()),
        "array"=>DslValue::Array(node["items"].as_array().unwrap().iter().map(intrinsic_node).collect()),
        "object"=>DslValue::Object(node["members"].as_array().unwrap().iter().map(|member|(member["key"].as_str().unwrap().into(),intrinsic_node(&member["node"]))).collect()),
        _=>panic!("intrinsic corpus has no authored node authority"),
    }
}

#[test]
fn borrowed_projected_pack_cursor_intrinsic_order_duplicates_and_exact_grants() {
    let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🌱️intrinsic/🔣️.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let source=intrinsic_node(&row["node"]);let field=row["fieldId"].as_u64().unwrap()as u16;let bytes=expected(row["expectedHex"].as_str().unwrap());
        for copy in corpus["copyGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize) {
            for width in corpus["outputGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize) {
                let(mut cursor,birth,free)=semio_framework_trace_memory_testing::observe_backing(BorrowedProjectedPackCursor::default);assert_eq!((birth,free),(0,0));
                let mut output=[0;256];let mut actual=Vec::new();let mut complete=false;
                for _ in 0..20000 {
                    let demand=cursor.next_capacity_byte_demand().unwrap();let minimum=cursor.next_minimum_copy_bytes();let admitted=RetainedCloneGrant{maximum_copy_bytes:copy.max(minimum),..grant(demand,0)};
                    let(zero,birth,free)=turn(RetainedCloneGrant{maximum_items:0,..admitted},|effect|cursor.advance_intrinsic(&source,field,&mut output[..width],effect).unwrap());assert_eq!(zero.progress,Default::default());assert_eq!((birth,free),(0,0));
                    if minimum!=0 {let(denied,birth,free)=turn(RetainedCloneGrant{maximum_copy_bytes:minimum-1,..admitted},|effect|cursor.advance_intrinsic(&source,field,&mut output[..width],effect).unwrap());assert_eq!(denied.progress,Default::default());assert_eq!((birth,free),(0,0));}
                    if demand!=0 {let(denied,birth,free)=turn(RetainedCloneGrant{maximum_capacity_bytes:demand-1,..admitted},|effect|cursor.advance_intrinsic(&source,field,&mut output[..width],effect).unwrap());assert_eq!(denied.progress,Default::default());assert_eq!((birth,free),(0,0));assert_eq!(cursor.next_capacity_byte_demand().unwrap(),demand);}
                    let(step,birth,free)=turn(admitted,|effect|cursor.advance_intrinsic(&source,field,&mut output[..width],effect).unwrap());assert!(step.progress.fits(admitted));assert_eq!(birth,step.progress.retained_capacity_bytes);assert_eq!(free,0);assert!(step.written_bytes<=copy.min(64).min(width));actual.extend_from_slice(&output[..step.written_bytes]);
                    if step.complete{complete=true;break;}
                }
                if complete {let(step,birth,free)=turn(RetainedCloneGrant::default(),|effect|cursor.advance_intrinsic(&source,field,&mut output,effect).unwrap());assert!(step.complete);assert_eq!(step.progress,Default::default());assert_eq!((birth,free),(0,0));}close(&mut cursor);assert!(complete,"intrinsic case {} did not complete",row["name"].as_str().unwrap());assert_eq!(actual,bytes);
                let(_,birth,free)=turn(stock(),|effect|drop(cursor));assert_eq!((birth,free),(0,0));
            }
        }
        for stop in corpus["cancelStops"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize){let mut cursor=BorrowedProjectedPackCursor::default();let mut output=[0;64];let mut actual=Vec::new();for _ in 0..stop{let demand=cursor.next_capacity_byte_demand().unwrap();let step=turn(grant(demand,0),|effect|cursor.advance_intrinsic(&source,field,&mut output,effect)).0.unwrap();actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}assert!(bytes.starts_with(&actual));close(&mut cursor);}
    }
}

#[test]
fn borrowed_pack_failure_preserves_real_comparison_and_original_symbol_backing() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/⚠️failure/🔣️.json")).unwrap();
    let p=&rows["policy"];
    let policy=RetainedCloneGrant { maximum_items:p["maximumItems"].as_u64().unwrap()as usize, maximum_copy_bytes:p["maximumCopyBytes"].as_u64().unwrap()as usize, maximum_capacity_bytes:p["maximumCapacityBytes"].as_u64().unwrap()as usize, maximum_release_bytes:p["maximumReleaseBytes"].as_u64().unwrap()as usize, maximum_depth:p["maximumDepth"].as_u64().unwrap()as usize };
    let source=DslValue::String(rows["examples"][0]["text"].as_str().unwrap().into());
    let original=match &source { DslValue::String(text)=>text.as_ptr(), _=>unreachable!() };
    let mut cursor=BorrowedProjectedPackCursor::default();
    let mut retained=0;
    while !cursor.symbols.has_reserved_slot() {
        let(outcome,birth,free)=turn(policy,|effect|cursor.symbols.reserve_one(effect));let step=match outcome.result{Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(step))=>step,_=>panic!("original symbol reservation was refused or denied")};
        assert_eq!(birth,step.allocated_bytes);assert_eq!(free,0);assert!(birth<=policy.maximum_capacity_bytes);retained+=birth;
    }
    while !cursor.order.has_reserved_slot() {
        let(outcome,birth,free)=turn(policy,|effect|cursor.order.reserve_one(effect));let step=match outcome.result{Ok(semio_framework_value_persistent::list::PagedListReservationOutcome::Ready(step))=>step,_=>panic!("original symbol order reservation was refused or denied")};
        assert_eq!(birth,step.allocated_bytes);assert_eq!(free,0);assert!(birth<=policy.maximum_capacity_bytes);retained+=birth;
    }
    cursor.symbols.push_reserved(Symbol { path:[0;64], depth:0, occurrences:usize::MAX, selected:false, forced:false,key:None,rank:0,hash:7,next:NONE }).unwrap();
    cursor.order.push_reserved(0).unwrap();
    cursor.note=Some(Symbol { path:[0;64], depth:0, occurrences:1, selected:false, forced:false,key:None,rank:0,hash:7,next:NONE });
    cursor.phase=Phase::Find;
    cursor.probe=0;
    let mut output=[0xa5;64];
    let(failure,birth,free)=turn(policy,|effect|cursor.advance_intrinsic(&source,1,&mut output,effect).unwrap_err());
    let receipt=failure.reason.retained_progress();
    assert_eq!(failure.written_bytes,0);assert_eq!((birth,free),(0,0));assert_eq!(output,[0xa5;64]);
    assert_eq!(receipt.copied_items,1);assert_eq!(receipt.copied_bytes,rows["examples"][0]["failure"]["reason"]["retainedProgress"]["copiedBytes"].as_u64().unwrap()as usize);
    assert!(receipt.fits(policy));assert_eq!(failure.reason.message,rows["examples"][0]["failure"]["reason"]["message"].as_str().unwrap());
    assert_eq!(match &source {DslValue::String(text)=>text.as_ptr(),_=>unreachable!()},original);
    let mut released=0;
    for _ in 0..64 {
        let(step,birth,free)=turn(policy,|effect|cursor.close(effect).unwrap());
        assert_eq!(birth,0);assert_eq!(free,step.progress.released_bytes);assert!(step.progress.fits(policy));released+=free;
        if step.complete {break;}
    }
    assert!(cursor.terminal_is_empty());assert_eq!(released,retained);
}


#[test]
fn borrowed_pack_flat_intrinsic_uses_only_original_actual_depth_and_receipts(){
    let rows:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/⚠️failure/🔣️.json")).unwrap();
    let row=&rows["depthProbe"];let source=DslValue::Bool(row["source"].as_bool().unwrap());let field=row["fieldId"].as_u64().unwrap()as u16;
    let p=&rows["policy"];let policy=RetainedCloneGrant{maximum_items:p["maximumItems"].as_u64().unwrap()as usize,maximum_copy_bytes:4096,maximum_capacity_bytes:p["maximumCapacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:p["maximumReleaseBytes"].as_u64().unwrap()as usize,maximum_depth:row["maximumDepth"].as_u64().unwrap()as usize};
    let mut cursor=BorrowedProjectedPackCursor::default();let mut output=[0;64];let mut actual=Vec::new();
    for _ in 0..256+BUCKET_ROWS+16{
        let(denied,requested,released)=turn(RetainedCloneGrant{maximum_depth:0,..policy},|effect|cursor.advance_intrinsic(&source,field,&mut output,effect).unwrap());
        assert_eq!(denied.progress,Default::default());assert_eq!((requested,released),(0,0));
        assert!(cursor.next_advance_depth_demand().unwrap()<=policy.maximum_depth);
        let(step,requested,released)=turn(policy,|effect|cursor.advance_intrinsic(&source,field,&mut output,effect).unwrap());
        assert!(step.progress.fits(policy));assert_eq!(requested,step.progress.retained_capacity_bytes);assert_eq!(released,step.progress.released_bytes);actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}
    }
    assert!(cursor.is_complete());assert_eq!(actual,expected(row["expectedHex"].as_str().unwrap()));
    let mut step=BorrowedProjectedPackProgress::default();for _ in 0..256+BUCKET_ROWS+16{let(next,requested,released)=turn(policy,|effect|cursor.close(effect).unwrap());assert_eq!((requested,released),(next.progress.retained_capacity_bytes,next.progress.released_bytes));step=next;if step.complete{break;}}
    assert!(step.complete);assert!(step.progress.fits(policy));
}

static LAW_FIELDS:[F;1]=[F::new(1,"items",B::List(text_shape))];
struct LawSource(Vec<String>);
impl FieldProjectionSource for LawSource {
    fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{match path{[]=>Ok(V::Record(&[1])),[0]=>Ok(V::List(self.0.len())),[0,index]=>Ok(V::Text(&self.0[*index])),_=>Err(invalid("law source path"))}}
}
/// 📐️ Runs discovery and order of `count` distinct eight-byte texts; every step is funded exactly and its heap equals its receipt. Returns the copied bytes and the step count.
fn discovery_copy(count:usize)->(usize,usize){
    let texts:Vec<String>=(0..count).map(|index|format!("{:08x}",(index as u32).wrapping_mul(2654435761))).collect();
    let source=LawSource(texts.clone());let spec=BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&LAW_FIELDS};
    let mut cursor=BorrowedProjectedPackCursor::default();let mut output=[0;64];let (mut copied,mut steps)=(0,0);
    while cursor.section()==BorrowedPackSection::Discovery {
        let demand=cursor.next_capacity_byte_demand().unwrap();let admitted=grant(demand,0);
        let (step,birth,free)=turn(admitted,|effect|cursor.advance(&source,spec,&mut output,effect).unwrap());
        assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert!(step.progress.fits(admitted));assert_ne!(step.progress,Default::default(),"a funded discovery step makes progress");
        copied+=step.progress.copied_bytes;steps+=1;
    }
    let mut sorted=texts;sorted.sort();
    assert_eq!(cursor.symbols.len(),count);
    for (index,text) in sorted.iter().enumerate(){let symbol=cursor.symbols[cursor.order[index] as usize];assert_eq!(&source.0[symbol.path[1]],text);}
    close(&mut cursor);(copied,steps)
}

/// 🎟️ Page-header copy of reserving `count` elements of one paged list: the list writes one metadata step per page plus one for its root (the quote of an empty list's first reservation) and one leaf header of a `Vec` and three words per page.
fn reservation_copy<T,const N:usize>(count:usize)->usize{let pages=count.div_ceil(4096/size_of::<T>());let metadata=PagedList::<T,N>::empty().next_reserve_copy_byte_demand().unwrap();(pages+1)*metadata+pages*(size_of::<Vec<T>>()+3*size_of::<usize>())}

/// 📐️ Discovery plus order copy is at most `c N log2 N`: per symbol the eight hashed bytes, the head read, the chain probes, the symbol birth and one order slot; per merge pass and symbol one slot take and at most the 2 x 8 compared bytes; plus the fixed birth of the sixty-four frames and the 4,096-bucket index (their slots and page headers) and the page headers of the symbols and the order.
#[test]
fn borrowed_pack_discovery_and_order_copy_is_bounded_by_n_log_n_and_every_step_heap_equals_its_receipt() {
    let per_symbol=8+4+size_of::<Symbol>()+2*size_of::<u32>()+size_of::<u32>()+size_of::<u32>();
    let per_pass=size_of::<u32>()+2*8;
    let mut costs=Vec::new();
    for count in [1usize,2,3,17,256,1024,8192] {
        let fixed=64*size_of::<Frame>()+reservation_copy::<Frame,64>(64)+BUCKET_ROWS*size_of::<Bucket>()+reservation_copy::<Bucket,BUCKET_ROWS>(BUCKET_ROWS)+reservation_copy::<Symbol,SYMBOL_LIMIT>(count)+reservation_copy::<u32,SYMBOL_LIMIT>(count);
        let (copied,steps)=discovery_copy(count);
        let passes=(count.next_power_of_two().trailing_zeros()) as usize;
        let chain=2*size_of::<u32>()*(2+count/BUCKETS);
        let bound=fixed+count*(per_symbol+chain)+count*passes*per_pass+count*size_of::<u32>();
        assert!(copied<=bound,"{count} texts copied {copied} bytes over the derived bound {bound}");
        assert!(steps<=bound,"events never exceed copied bytes");
        costs.push((count,copied));
    }
    let (small,large)=(costs[costs.len()-3],costs[costs.len()-1]);
    assert!(large.1*small.0<small.1*large.0*3,"per-symbol copy grew faster than a logarithm: {costs:?}");
}

/// 🪙️ A ranked key is prepared under its Work ceiling before the hash adopts its bytes.
#[test]
fn funded_ranked_key_hash_is_transactional() {
    struct Source { calls: std::cell::Cell<usize>, text: String, requires: bool }
    impl FieldProjectionSource for Source {
        fn projection_requires_funding(&self)->bool{self.requires}
        fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{Err(invalid("unexpected unfunded projection"))}
        fn projection_key_work_demand(&self,_:&[usize],_:usize)->Result<u64,ValueError>{Ok(3)}
        fn projection_key_view_funded<'a>(&'a self,_:&[usize],_:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<TextReadView<'a>>,ValueError>{
            if effect.grant().maximum_items==0{return Ok(None)}
            assert!(effect.performed(2)?);self.calls.set(self.calls.get()+1);Ok(Some(TextReadView::from_str(&self.text)))
        }
    }
    let fixture:serde_json::Value=serde_json::from_str(include_str!("funded-hash.json")).unwrap();
    let source=Source{calls:std::cell::Cell::new(0),text:fixture["key"].as_str().unwrap().to_owned(),requires:true};
    let note=Symbol{path:[0;64],depth:0,occurrences:1,selected:false,forced:false,key:Some(0),rank:0,hash:0,next:NONE};
    let mut cursor=BorrowedProjectedPackCursor::default();cursor.phase=Phase::Hash;cursor.note=Some(note);cursor.hash=FNV_OFFSET;
    let policy=grant(0,0);
    let mut bank=EffectBank::new(Wallet::new(policy,100));
    for (units,items) in [(3,1),(4,0),(4,1)] {
        let mut allowed=policy;allowed.maximum_items=items;
        let result=bank.run(allowed,units,|effect|{
            let before=effect.performed_work();
            let prepared=note.prepare_text(&source,effect).unwrap();
            if let Some(text)=prepared { assert!(effect.performed(1).unwrap());let mut progress=RetainedCloneProgress::default();cursor.adopt_hash(note,text,64,&mut progress).unwrap();assert_eq!(progress.copied_bytes,source.text.len()); }
            RetainedWorkPoll::Complete(RetainedWorkOutcome::<(),()>{result:Ok(()),work:effect.performed_work()-before})
        }).0;
        assert!(matches!(result,RetainedWorkPoll::Complete(_)));
        assert_eq!(bank.take_admitted(),if units==4&&items==1{Some(true)}else{None});
        if units==3||items==0 {assert_eq!(cursor.hash,FNV_OFFSET);assert_eq!(cursor.symbol_offset,0);assert_eq!(source.calls.get(),0);} else {assert_eq!(cursor.hash,fixture["fnv1a32"].as_u64().unwrap() as u32);assert_eq!(cursor.symbol_offset,source.text.len());assert_eq!(source.calls.get(),1);}
    }
    close(&mut cursor);
    let source=Source{calls:std::cell::Cell::new(0),text:fixture["key"].as_str().unwrap().to_owned(),requires:true};
    let mut cursor=BorrowedProjectedPackCursor::default();cursor.phase=Phase::Hash;cursor.note=Some(note);cursor.hash=FNV_OFFSET;
    assert_eq!(cursor.next_advance_work_demand_with_source(&source).unwrap(),4);
    for units in [3,4] {
        let result=bank.run(policy,units,|effect|{let before=effect.performed_work();let mut output=[];let step=cursor.advance_intrinsic(&source,1,&mut output,effect).unwrap();if units==3{assert_eq!(step.progress.copied_items,0);assert!(cursor.identity.is_none());}else{assert_eq!(step.progress.copied_items,1);}RetainedWorkPoll::Complete(RetainedWorkOutcome::<(),()>{result:Ok(()),work:effect.performed_work()-before})}).0;
        assert!(matches!(result,RetainedWorkPoll::Complete(_)));
        assert_eq!(bank.take_admitted(),if units==4{Some(true)}else{None});
        if units==3{assert_eq!(cursor.hash,FNV_OFFSET);assert_eq!(cursor.symbol_offset,0);}else{assert_eq!(cursor.hash,fixture["fnv1a32"].as_u64().unwrap() as u32);}
    }
    close(&mut cursor);
}

/// 🌱️ A discovery shape is only borrowed after the complete action is funded.
#[test]
fn funded_discovery_shape_denial_preserves_source() {
 struct Source(std::cell::Cell<usize>);
 impl FieldProjectionSource for Source {
  fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{Err(invalid("unfunded shape"))}
  fn projection_work_demand(&self,_:&[usize])->Result<u64,ValueError>{Ok(3)}
  fn projection_view_funded<'a>(&'a self,_:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{assert!(effect.performed(2)?);self.0.set(self.0.get()+1);Ok(Some(V::IntrinsicBool(true)))}
 }
 let source=Source(std::cell::Cell::new(0));let policy=grant(0,0);let mut bank=EffectBank::new(Wallet::new(policy,100));
 for units in [3,4]{let result=bank.run(policy,units,|effect|{let before=effect.performed_work();let value=prepare_view(&source,&[],effect).unwrap();if units==3{assert!(value.is_none());}else{assert!(matches!(value,Some(V::IntrinsicBool(true))));assert!(effect.performed(1).unwrap());}RetainedWorkPoll::Complete(RetainedWorkOutcome::<(),()>{result:Ok(()),work:effect.performed_work()-before})}).0;assert!(matches!(result,RetainedWorkPoll::Complete(_)));assert_eq!(bank.take_admitted(),if units==4{Some(true)}else{None});assert_eq!(source.0.get(),usize::from(units==4));}
}

#[path = "💸️funded.rs"]
mod funded;

#[path = "funded-chunk.rs"]
mod funded_chunk;
