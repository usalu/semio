//! 💸️ Priced source views preserve portable Pack output and deny short work grants.
use super::*;
use std::cell::Cell;

struct Priced<T>(T, Cell<usize>, u64, u64);
impl<T: FieldProjectionSource> FieldProjectionSource for Priced<T> {
    fn projection_view(&self, _: &[usize]) -> Result<V<'_>, ValueError> { Err(invalid("unfunded original view")) }
    fn projection_work_demand(&self, _: &[usize]) -> Result<u64, ValueError> { Ok(self.2) }
    fn projection_key_work_demand(&self, _: &[usize], _: usize) -> Result<u64, ValueError> { Ok(self.2) }
    fn projection_key_view(&self, _: &[usize], _: usize) -> Result<TextReadView<'_>, ValueError> { Err(invalid("unfunded original key")) }
    fn projection_key_view_funded<'a>(&'a self, path: &[usize], index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<TextReadView<'a>>, ValueError> {
        if !effect.performed(self.3)? { return Ok(None); }
        self.1.set(self.1.get() + 1);
        self.0.projection_key_view(path, index).map(Some)
    }
    fn projection_view_funded<'a>(&'a self, path: &[usize], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<V<'a>>, ValueError> {
        if !effect.performed(self.3)? { return Ok(None); }
        self.1.set(self.1.get() + 1);
        self.0.projection_view(path).map(Some)
    }
}

fn priced_turn<T: FieldProjectionSource>(bank: &mut EffectBank, cursor: &mut BorrowedProjectedPackCursor, source: &Priced<T>, spec: BorrowedRecordSpec, output: &mut [u8], work: u64) -> Option<(Result<BorrowedProjectedPackProgress, BorrowedProjectedPackFailure>, u128)> {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 0, maximum_depth: 256 };
    let (poll, _) = bank.run(grant, work, |effect| {
        let before = effect.performed_work();
        let result = cursor.advance(source, spec, output, effect);
        let spent = effect.performed_work() - before;
        RetainedWorkPoll::Complete(RetainedWorkOutcome::<_, ()> { result: Ok((result, spent)), work: spent })
    });
    assert_ne!(bank.take_admitted(), Some(false));
    match poll { RetainedWorkPoll::Complete(done) => Some(done.result.unwrap()), RetainedWorkPoll::Pending { .. } => None }
}

fn assert_priced<T: FieldProjectionSource>(source: Priced<T>, spec: BorrowedRecordSpec, expected_bytes: &[u8], law: &serde_json::Value) -> bool {
    let stock = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 40, maximum_capacity_bytes: 1 << 40, maximum_release_bytes: 1 << 40, maximum_depth: 1 << 10 };
    let mut bank = EffectBank::new(Wallet::new(stock, 1 << 50));
    let mut cursor = BorrowedProjectedPackCursor::default();
    let mut actual = Vec::new();
    let mut output = [0xa5; 64];
    let mut pair_seen = false;
    for _ in 0..40000 {
        let quote = cursor.next_advance_work_demand_with_source(&source).unwrap();
        let capacity = cursor.next_capacity_byte_demand().unwrap();
        let depth = cursor.next_advance_depth_demand().unwrap();
        let calls = source.1.get();
        let saved = output;
        if quote > 0 {
            if let Some((step, spent)) = priced_turn(&mut bank, &mut cursor, &source, spec, &mut output, quote - 1) {
                let step = step.unwrap();
                assert_eq!(step.progress, RetainedCloneProgress::default());
                assert_eq!(step.written_bytes, 0);
                assert_eq!(spent, 0);
            }
            assert_eq!(output, saved);
            assert_eq!(source.1.get(), calls);
            assert_eq!(cursor.next_capacity_byte_demand().unwrap(), capacity);
            assert_eq!(cursor.next_advance_depth_demand().unwrap(), depth);
            assert_eq!(cursor.next_advance_work_demand_with_source(&source).unwrap(), quote);
        }
        let (step, spent) = priced_turn(&mut bank, &mut cursor, &source, spec, &mut output, quote).expect("exact work must admit");
        let step = step.unwrap();
        assert!(spent <= u128::from(quote));
        if quote == law["pairQuote"].as_u64().unwrap() && source.1.get() == calls + 2 {
            assert_eq!(spent, u128::from(law["pairSettled"].as_u64().unwrap()));
            pair_seen = true;
        }
        actual.extend_from_slice(&output[..step.written_bytes]);
        if step.complete { break; }
    }
    assert!(cursor.is_complete());
    assert!(source.1.get() > 0);
    assert_eq!(actual, expected_bytes);
    close(&mut cursor);
    pair_seen
}

#[test]
fn priced_record_and_table_match_portable_bytes_and_deny_short_work() {
    let corpus = fixture();
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/💸️work/🔣️.json")).unwrap();
    let mut pair_seen = false;
    for (index, row) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let source = Priced(Node::parse(row), Cell::new(0), law["projectionQuote"].as_u64().unwrap(), law["projectionSettled"].as_u64().unwrap());
        let spec = BorrowedRecordSpec { keyword: None, layout: RecordLayout::Inline, fields: match index { 0 => &ROOT_FIELDS, 1 => &[], 2 => &LONG_FIELDS, _ => &TABLE_FIELDS } };
        pair_seen |= assert_priced(source, spec, &expected(corpus["expectedHex"][index].as_str().unwrap()), &law);
    }
    assert!(pair_seen, "portable corpus must exercise a two-projection comparison");
}

struct Branch<'a>(&'a serde_json::Value);
impl FieldProjectionSource for Branch<'_> {
    fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> {
        if path.is_empty() { return Ok(V::Record(&[1])); }
        if path[0] != 0 { return Err(invalid("branch ordinal")); }
        let row = self.0;
        let tail = &path[1..];
        Ok(match row["kind"].as_str().unwrap() {
            "map" => if tail.is_empty() { V::Map(row["pairs"].as_array().unwrap().len()) } else { row["pairs"][tail[0]][1].as_str().map_or(V::Absent, V::Text) },
            "statements" => if tail.is_empty() { V::Statements(row["values"].as_array().unwrap().len()) } else if tail.len() == 1 { V::Record(&[0]) } else { V::Text(row["values"][tail[0]].as_str().unwrap()) },
            "wire" => if tail.is_empty() { V::Wire(Some(row["directed"].as_bool().unwrap())) } else if tail[0] == 8 { V::IntrinsicNull } else { row["slots"][tail[0]].as_str().map_or(V::Absent, V::Text) },
            _ => return Err(invalid("branch kind")),
        })
    }
    fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        if path != [0] { return Err(invalid("branch key path")); }
        Ok(if self.0["kind"] == "map" { self.0["pairs"][index][0].as_str().unwrap() } else { self.0["keyword"].as_str().unwrap() })
    }
}

#[test]
fn priced_map_statements_and_wire_match_portable_bytes_and_deny_short_work() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧩️branches/🔣️.json")).unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/💸️work/🔣️.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let fields = match row["kind"].as_str().unwrap() { "map" => &MAP_FIELDS, "statements" => &STMT_FIELDS, _ => &WIRE_FIELDS };
        let spec = BorrowedRecordSpec { keyword: None, layout: RecordLayout::Inline, fields };
        assert_priced(Priced(Branch(row), Cell::new(0), law["projectionQuote"].as_u64().unwrap(), law["projectionSettled"].as_u64().unwrap()), spec, &expected(row["expectedHex"].as_str().unwrap()), &law);
    }
}

#[test]
fn priced_expression_matches_portable_ast_corpus() {
    use semio_framework_dsl_record::{ExprOp, ExprValue as E};
    fn expression(node: &serde_json::Value) -> E {
        match node[0].as_str().unwrap() {
            "num" => E::Num(node[1].as_f64().unwrap()),
            "var" => E::Var(node[1].as_str().unwrap().into()),
            "neg" => E::Neg(Box::new(expression(&node[1]))),
            "binary" => E::Binary(match node[1].as_str().unwrap() { "add" => ExprOp::Add, "sub" => ExprOp::Sub, "mul" => ExprOp::Mul, _ => ExprOp::Div }, Box::new(expression(&node[2])), Box::new(expression(&node[3]))),
            "call" => E::Call(node[1].as_str().unwrap().into(), node[2].as_array().unwrap().iter().map(expression).collect()),
            _ => panic!("expression fixture"),
        }
    }
    struct Source(E);
    impl FieldProjectionSource for Source {
        fn projection_view(&self, path: &[usize]) -> Result<V<'_>, ValueError> { match path { [] => Ok(V::Record(&[1])), [0] => Ok(V::Expr(&self.0)), _ => Err(invalid("expression source path")) } }
    }
    static FIELDS: [F; 1] = [F::new(1, "formula", B::Expr)];
    let spec = BorrowedRecordSpec { keyword: None, layout: RecordLayout::Inline, fields: &FIELDS };
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧮️expression/🔣️.json")).unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/💸️work/🔣️.json")).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let source = Priced(Source(expression(&row["ast"])), Cell::new(0), law["projectionQuote"].as_u64().unwrap(), law["projectionSettled"].as_u64().unwrap());
        assert_priced(source, spec, &expected(row["bodyHex"].as_str().unwrap()), &law);
    }
}

#[test]
fn borrowed_pack_source_preserves_original_funded_view_and_key(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/💸️work/🔣️.json")).unwrap();
 let quote=law["pairQuote"].as_u64().unwrap();let row=serde_json::json!({"kind":"map","pairs":[["key","value"]]});
 let source=Priced(Branch(&row),Cell::new(0),quote,quote);let borrowed=semio_framework_pack_record_encode::BorrowedPackSource::new(&source);
 assert_eq!(borrowed.projection_identity(),source.projection_identity());assert_eq!(borrowed.projection_work_demand(&[]).unwrap(),quote);assert_eq!(borrowed.projection_key_work_demand(&[0],0).unwrap(),quote);
 let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};let mut bank=EffectBank::new(Wallet::new(stock,1<<30));
 for is_key in [false,true]{for limit in [quote-1,quote]{let before=source.1.get();let (poll,_)=bank.run(stock,limit,|effect|{let old=effect.performed_work();let ready=if is_key{borrowed.projection_key_view_funded(&[0],0,effect).unwrap().is_some()}else{borrowed.projection_view_funded(&[],effect).unwrap().is_some()};RetainedWorkPoll::Complete(RetainedWorkOutcome::<_,()>{result:Ok((ready,effect.performed_work()-old)),work:effect.performed_work()-old})});assert_ne!(bank.take_admitted(),Some(false));let RetainedWorkPoll::Complete(done)=poll else{panic!("funded turn pending")};let(ready,spent)=done.result.unwrap();assert_eq!(ready,limit==quote);assert_eq!(spent,if ready{u128::from(quote)}else{0});assert_eq!(source.1.get(),before+usize::from(ready));}}
}
