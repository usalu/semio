//! ♻️ Actual Rewriting parent fields and semantic SQL, before Native provider opt-in.
use semio_os_kernel::{sqlite_snapshot::SqliteSnapshotControl, sqlite_snapshot::SnapshotEncoding};
use crate::standards::v1::subsets::any::io::sqlite::snapshot::{encoding};
use semio_framework_test_original_snapshot_owners as original_owners;
use ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot as _;
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_framework_graph_manifest::PropertyValue;
use crate::standards::v1::subsets::any::schema::rule::{ParameterKind, ParameterSpec, Rule};
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};
fn laws() -> serde_json::Value {
    serde_json::from_str(runtime_fixture_text("../../🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()
}
fn words() -> Vec<u64> {
    laws()["binary64Bits"].as_array().unwrap().iter().map(|v| u64::from_str_radix(v.as_str().unwrap(), 16).unwrap()).collect()
}
fn property(v: &serde_json::Value, word: u64) -> PropertyValue {
    match v["variant"].as_str().unwrap() {
        "null" => PropertyValue::Null,
        "bool" => PropertyValue::Bool(v["value"].as_bool().unwrap()),
        "number" => PropertyValue::Number(f64::from_bits(word)),
        "string" => PropertyValue::String(v["value"].as_str().unwrap().into()),
        "array" => PropertyValue::Array(v["elements"].as_array().unwrap().iter().map(|v| property(v, word)).collect()),
        "object" => PropertyValue::Object(v["members"].as_array().unwrap().iter().map(|v| (v["key"].as_str().unwrap().into(), property(&v["value"], word))).collect()),
        _ => panic!("neutral property variant"),
    }
}
fn read_intrinsic(value:&serde_json::Value)->semio_framework_value::DslValue{
 use semio_framework_value::{DslValue,Number};
 match value{
  serde_json::Value::Object(fields)if fields.len()==1&&fields.contains_key("bits")=>DslValue::Number(Number::Float(f64::from_bits(u64::from_str_radix(fields["bits"].as_str().unwrap(),16).unwrap()))),
  serde_json::Value::Object(fields)=>DslValue::object(fields.iter().map(|(key,value)|(key.clone(),read_intrinsic(value)))),
  serde_json::Value::Array(values)=>DslValue::Array(values.iter().map(read_intrinsic).collect()),
  value=>DslValue::from(value),
 }
}
fn view_intrinsic(value:&semio_framework_value::DslValue)->serde_json::Value{
 use semio_framework_value::{DslValue,Number};
 match value{
  DslValue::Number(Number::Float(value))=>serde_json::json!({"bits":format!("{:016x}",value.to_bits())}),
  DslValue::Number(Number::UInt(value))=>serde_json::json!(value),DslValue::Number(Number::Int(value))=>serde_json::json!(value),
  DslValue::Null=>serde_json::Value::Null,DslValue::Bool(value)=>serde_json::json!(value),DslValue::String(value)=>serde_json::json!(value),DslValue::Bytes(value)=>serde_json::json!(value),
  DslValue::Array(values)=>serde_json::Value::Array(values.iter().map(view_intrinsic).collect()),
  DslValue::Object(fields)=>serde_json::Value::Object(fields.iter().map(|(key,value)|(key.clone(),view_intrinsic(value))).collect()),
 }
}

fn tagged_property(value:&serde_json::Value,word:u64)->PropertyValue{
 match value["kind"].as_str().unwrap(){
  "null"=>PropertyValue::Null,"bool"=>PropertyValue::Bool(value["value"].as_bool().unwrap()),"number"=>PropertyValue::Number(f64::from_bits(word)),"string"=>PropertyValue::String(value["value"].as_str().unwrap().into()),
  "array"=>PropertyValue::Array(value["values"].as_array().unwrap().iter().map(|value|tagged_property(value,word)).collect()),
  "object"=>PropertyValue::Object(value["values"].as_object().unwrap().iter().map(|(key,value)|(key.clone(),tagged_property(value,word))).collect()),
  _=>panic!("neutral tagged property variant"),
 }
}
fn neutral_rule(value:&serde_json::Value,word:u64)->Rule{
 use semio_framework_value::FromValue;
 let mut plain=value.clone();plain["parameters"]=serde_json::json!([]);
 let mut rule=Rule::from_value(read_intrinsic(&plain)).unwrap();
 rule.parameters=value["parameters"].as_array().unwrap().iter().map(|value|ParameterSpec{name:value["name"].as_str().unwrap().into(),kind:match value["kind"].as_str().unwrap(){"string"=>ParameterKind::String,"number"=>ParameterKind::Number,"boolean"=>ParameterKind::Boolean,_=>panic!("neutral parameter family")},default:tagged_property(&value["default"],word)}).collect();
 rule
}

fn full(word:u64)->RewritingSnapshot{
 use semio_framework_value::FromValue;
 let l=laws();let c=&l["nativeCase"];
 RewritingSnapshot{
  working_graph:semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot::from_value(read_intrinsic(&c["workingGraph"])).unwrap(),
  rule:neutral_rule(&c["rule"],word),
  parameter_bindings:c["parameterBindings"].as_array().unwrap().iter().map(|v|(v["key"].as_str().unwrap().into(),property(&v["value"],word))).collect(),
  rule_layout:c["ruleLayout"].as_array().unwrap().iter().map(|v|(v["key"].as_str().unwrap().into(),LayoutPoint{x:f64::from_bits(word),y:f64::from_bits(word)})).collect(),
 }
}

struct Owned(Option<RewritingSnapshot>);
impl Owned {
    fn new(v: RewritingSnapshot) -> Self {
        Self(Some(v))
    }
}
impl std::ops::Deref for Owned {
    type Target = RewritingSnapshot;
    fn deref(&self) -> &RewritingSnapshot {
        self.0.as_ref().unwrap()
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        if let Some(v) = self.0.take() {
            semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::content::retire_owned_to_terminal(v).expect("rewriting fixture retirement");
        }
    }
}
fn assert_property(a: &PropertyValue, b: &PropertyValue) {
    match (a, b) {
        (PropertyValue::Null, PropertyValue::Null) => {}
        (PropertyValue::Bool(a), PropertyValue::Bool(b)) => assert_eq!(a, b),
        (PropertyValue::Number(a), PropertyValue::Number(b)) => assert_eq!(a.to_bits(), b.to_bits()),
        (PropertyValue::String(a), PropertyValue::String(b)) | (PropertyValue::Integer(a), PropertyValue::Integer(b)) | (PropertyValue::Ref(a), PropertyValue::Ref(b)) => assert_eq!(a, b),
        (PropertyValue::Bytes(a), PropertyValue::Bytes(b)) => assert_eq!(a, b),
        (PropertyValue::Array(a), PropertyValue::Array(b)) => {
            assert_eq!(a.len(), b.len());
            for (a, b) in a.iter().zip(b) {
                assert_property(a, b)
            }
        }
        (PropertyValue::Object(a), PropertyValue::Object(b)) => {
            assert_eq!(a.len(), b.len());
            for ((ka, a), (kb, b)) in a.iter().zip(b) {
                assert_eq!(ka, kb);
                assert_property(a, b)
            }
        }
        _ => panic!("property domain changed"),
    }
}
fn assert_full(a: &RewritingSnapshot, b: &RewritingSnapshot) {
    assert_eq!(view_intrinsic(&semio_framework_value::ToValue::to_value(&a.working_graph)),view_intrinsic(&semio_framework_value::ToValue::to_value(&b.working_graph)));
    assert_eq!(view_intrinsic(&semio_framework_value::ToValue::to_value(&a.rule)),view_intrinsic(&semio_framework_value::ToValue::to_value(&b.rule)));
    assert_eq!(a.parameter_bindings.len(), b.parameter_bindings.len());
    for ((ka, a), (kb, b)) in a.parameter_bindings.iter().zip(&b.parameter_bindings) {
        assert_eq!(ka, kb);
        assert_property(a, b)
    }
    assert_eq!(a.rule_layout.len(), b.rule_layout.len());
    for ((ka, a), (kb, b)) in a.rule_layout.iter().zip(&b.rule_layout) {
        assert_eq!(ka, kb);
        assert_eq!(a.x.to_bits(), b.x.to_bits());
        assert_eq!(a.y.to_bits(), b.y.to_bits())
    }
}
#[test]
fn sqlite_snapshot_rewriting_exact_values_round_trip_as_owned_scalars() {
    use store::sqlite_snapshot::SqliteDatabaseLimits;
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️exact-values.json")).unwrap();
    let mut snapshot=full(0);
    snapshot.parameter_bindings.insert("integer".into(),PropertyValue::Integer(fixture["integer"].as_str().unwrap().into()));
    snapshot.parameter_bindings.insert("reference".into(),PropertyValue::Ref(fixture["reference"].as_str().unwrap().into()));
    snapshot.parameter_bindings.insert("bytes".into(),PropertyValue::Bytes(fixture["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect()));
    let expected=Owned::new(snapshot);
    let mut control=SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default());
    let database=expected.to_sqlite_database(&mut control).unwrap();
    let mut control=SqliteSnapshotControl::new(&mut |_|true,SqliteDatabaseLimits::default());
    let actual=Owned::new(RewritingSnapshot::from_sqlite_database(&database,&mut control).unwrap());
    assert_full(&actual,&expected);
    let values=database.table("rewriting_value").unwrap();
    let bodies=database.table("rewriting_scalar").unwrap();
    for (variant,blob) in [("integer",false),("ref",false),("bytes",true)] {
        let row=values.rows.iter().find(|row|row.text(1).unwrap()==variant).unwrap();
        let body=bodies.rows.iter().find(|body|body.integer(1).unwrap()==row.rowid).unwrap();
        if blob {assert_eq!(body.blob(2).unwrap(),&[0,1,127,128,255]);} else {assert!(body.text(2).is_ok());}
    }
}
#[test]
fn sqlite_snapshot_rewriting_actual_bare_parent_owns_capability() {
    assert!(RewritingSnapshot::sqlite_snapshot_codec().is_some(), "Rewriting parent lacks semantic SQLite capability");
}
#[test]
fn sqlite_snapshot_rewriting_binary_keeps_all_authored_strings_and_property_words() {
    for word in words() {
        let expected = Owned::new(full(word));
        let actual = Owned::new(RewritingSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap());
        assert_full(&actual, &expected)
    }
}
#[test]
fn sqlite_snapshot_rewriting_text_keeps_all_authored_strings_and_property_words() {
    for word in words() {
        let expected = Owned::new(full(word));
        let actual = Owned::new(RewritingSnapshot::parse_dsl(&expected.print_dsl()).unwrap());
        assert_full(&actual, &expected)
    }
}
#[test]
fn sqlite_snapshot_rewriting_genuine_controlled_record_covers_actual_recursive_property_domain() {
    for word in words() {
        let expected = Owned::new(full(word));
        let producer = RewritingSnapshot::__dsl_spec_producer();
        let mut yes = |_| true;
        let mut output = semio_framework_value::NativeEncodeControl::new(32 << 20, &mut yes);
        (producer.encoding)(&mut output).unwrap();
        let record = expected.__dsl_to_record_controlled(&mut output).unwrap();
        let mut yes = |_| true;
        let mut input = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(32 << 20, &mut yes);
        (producer.decoding)(&mut input).unwrap();
        let actual = Owned::new(RewritingSnapshot::__dsl_from_record_controlled(&record, &mut input).unwrap());
        assert_full(&actual, &expected)
    }
}
#[test]
fn sqlite_snapshot_rewriting_declared_json_retains_layout_words_and_all_property_states() {
    use crate::standards::v1::subsets::any::io::{export::serializers::artifacts::json::v_rfc8259::any as writer, import::deserializers::artifacts::json::v_rfc8259::any as reader};
    for word in words() {
        let expected = Owned::new(full(word));
        let bytes = writer::serialize_bytes(&expected).unwrap();
        let oracle: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        for key in ["x", "y"] {
            assert_eq!(oracle["ruleLayout"][""][key]["bits"].as_str(), Some(format!("{word:016x}").as_str()))
        }
        let actual = Owned::new(reader::deserialize_bytes(&bytes).unwrap());
        assert_full(&actual, &expected)
    }
}
#[test]
fn sqlite_snapshot_rewriting_independent_sqlite_interprets_all_nineteen_domain_tables() {
    let script = r#"import{Database}from'bun:sqlite';const d=new Database(':memory:',{safeIntegers:true});d.exec(process.argv[1]);const l=JSON.parse(process.argv[2]),s=l.nativeCase,tables=d.query("SELECT name FROM sqlite_schema WHERE type='table'").all();if(tables.length!==19)throw Error('table count');for(const{name}of tables)if(d.query('PRAGMA table_info('+name+')').all().length!==l.tableWidths[name])throw Error(name);
const seq=new Map(),put=(table,...cells)=>{const id=(seq.get(table)||0)+1;seq.set(table,id);d.query('INSERT INTO '+table+' VALUES('+[id,...cells].map(()=>'?').join(',')+')').run(id,...cells);return id;};
const num=hex=>{const bits=BigInt('0x'+hex),dv=new DataView(new ArrayBuffer(8));dv.setBigUint64(0,bits);const value=dv.getFloat64(0),kind=Number.isNaN(value)?'nan':value===Infinity?'positiveInfinity':value===-Infinity?'negativeInfinity':'finite';return[Number.isFinite(value)?value:null,BigInt.asIntN(64,bits),kind];};
const property=v=>{const family=v.variant||v.kind,id=put('rewriting_value',family);if(family==='bool')put('rewriting_boolean',id,v.value?1:0);if(family==='number')put('rewriting_number',id,...num(v.bits||v.value.bits));if(family==='string')put('rewriting_scalar',id,v.value);if(family==='array')(v.elements||v.values).forEach((child,n)=>put('rewriting_array_element',id,n,property(child)));if(family==='object'){const entries=v.members?.map(row=>[row.key,row.value])||Object.entries(v.values);entries.sort((a,b)=>Buffer.compare(Buffer.from(a[0]),Buffer.from(b[0])));entries.forEach(([key,child],n)=>put('rewriting_object_member',id,n,key,property(child)));}return id;};
const jack=s.workingGraph,jid=put('jack_document',jack.schema,jack.name,jack.manifestId??null,jack.rootNodeId??null,jack.query),cam=jack.camera,x=num(cam.x.bits),y=num(cam.y.bits),z=num(cam.zoom.bits);put('jack_camera',jid,x[0],y[0],z[0],...x.slice(1),...y.slice(1),...z.slice(1));const child=jack.content;put('jack_content_child',jid,child.childId,child.target.artifactId,child.target.dialect.artifactKind,child.target.dialect.standard,child.target.dialect.subset);
const doc=put('rewriting_document',jid),r=s.rule,y_=r.strategy;const rid=put('rewriting_rule',doc,r.condition??null,y_.mode,y_.dangling,y_.injective?1:0,y_.limits.steps,y_.limits.elements,y_.limits.matches,y_.times??null);(r.groups??[]).forEach((group,n)=>put('rewriting_group',rid,n,group.name,group.condition??null));
r.nodes.forEach((node,n)=>{const nid=put('rewriting_node',rid,n,node.var,node.kind??null,node.role,node.group??null,node.ensure?1:0,node.newKind??null);node.ports.forEach((port,m)=>put('rewriting_port',nid,m,port.id,port.kind??null,port.direction??null,port.newKind??null,port.role??null,port.any===undefined?null:port.any?1:0,port.free===undefined?null:port.free?1:0));});
r.edges.forEach((edge,n)=>put('rewriting_edge',rid,n,edge.var,edge.kind??null,edge.role,edge.group??null,edge.ensure?1:0,edge.directed?1:0,edge.source.node,edge.source.port??null,edge.target.node,edge.target.port??null,edge.newKind??null));
r.assignments.forEach((value,n)=>put('rewriting_assignment',rid,n,value.var,value.property,value.expression));r.parameters.forEach((value,n)=>put('rewriting_parameter',rid,n,value.name,value.kind,property(value.default)));
s.parameterBindings.forEach(value=>put('rewriting_binding',doc,value.key,property(value.value)));s.ruleLayout.forEach(value=>{const x=num(value.xBits),y=num(value.yBits);put('rewriting_layout',doc,value.key,x[0],y[0],...x.slice(1),...y.slice(1));});
if(d.query('SELECT var FROM rewriting_node WHERE id=1').get().var!==r.nodes[0].var)throw Error('typed node');if(d.query('SELECT query FROM jack_document').get().query!==jack.query)throw Error('literal query');if(d.query('SELECT count(*) AS n FROM rewriting_assignment').get().n!==BigInt(r.assignments.length))throw Error('assignments');
for(const hex of l.binary64Bits){const word=BigInt('0x'+hex),v=num(hex);d.query('UPDATE rewriting_layout SET x=?,y=?,x_ieee754_bits=?,x_numeric_class=?,y_ieee754_bits=?,y_numeric_class=? WHERE id=1').run(v[0],v[0],v[1],v[2],v[1],v[2]);const row=d.query('SELECT x_ieee754_bits,x_numeric_class FROM rewriting_layout WHERE id=1').get();if(BigInt.asUintN(64,row.x_ieee754_bits).toString(16).padStart(16,'0')!==hex||row.x_numeric_class!==v[2])throw Error('word');}
if(d.query('PRAGMA foreign_key_check').all().length)throw Error('fk');d.close();"#;
    let out = std::process::Command::new("bun").args(["-e", script, runtime_fixture_text("../../🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql"), &laws().to_string()]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
#[test]
fn sqlite_snapshot_rewriting_real_large_authored_string_control_is_interior() {
    let mut value = full(0);
    value.working_graph.query = "😀".repeat(32768);
    let expected = Owned::new(value);
    let mut saw = false;
    let mut callback = |e: semio_framework_value::native_encoding::NativeEncodeProgress| {
        if e.total >= 65536 && e.completed >= 65536 && e.completed < e.total {
            saw = true;
            false
        } else {
            true
        }
    };
    let mut output = semio_framework_value::NativeEncodeControl::new(32 << 20, &mut callback);
    assert!(expected.__dsl_to_record_controlled(&mut output).is_err());
    drop(output);
    assert!(saw);
}
#[test]
fn sqlite_snapshot_rewriting_actual_erased_parent_queries_independent_authored_strings() {
    use store::sqlite_snapshot::*;
    let codec = store::bare_artifact_codec::<RewritingSnapshot, crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation>(crate::standards::v1::subsets::any::schema::model::REWRITE_RULE_SCHEMA).snapshot_sqlite.expect("missing parent capability");
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.trinity.rewriting".into(), standard: "1".into(), subset: "*".into() };
    let expected = Owned::new(full(0));
    for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
        let payload = match encoding {
            SnapshotEncoding::Binary => store::io_schema::IoPayload::Binary(expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()),
            SnapshotEncoding::Text => store::io_schema::IoPayload::Text(expected.print_dsl()),
        };
        let mut database = None;
        original_owners::with_decoding(|native_owner| (codec.export)(crate::standards::v1::subsets::any::schema::model::REWRITE_RULE_SCHEMA, &dialect, &payload, &mut database, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.unwrap();
        let database = database.expect("exported SQLite database").unwrap().value;
        assert_eq!(database.tables.len(), 19);
        let root = database.table("rewriting_document").unwrap().single_row().unwrap();
        let graph=database.table("jack_document").unwrap().single_row().unwrap();
        assert_eq!(root.integer(1).unwrap(),graph.rowid);
        assert_eq!(graph.text(2).unwrap(),expected.working_graph.name);
        assert_eq!(graph.text(5).unwrap(),expected.working_graph.query);
        let rule=database.table("rewriting_rule").unwrap().single_row().unwrap();
        assert_eq!(rule.optional_text(2).unwrap(),expected.rule.condition.as_deref());
        let mut payload = None;
        original_owners::with_encoding(|native_owner| (codec.import)(crate::standards::v1::subsets::any::schema::model::REWRITE_RULE_SCHEMA, &dialect, &mut Some(database), encoding, &mut payload, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()), native_owner)).result.unwrap();
        let payload = payload.expect("imported native payload").unwrap().value;
        let actual = Owned::new(match payload {
            store::io_schema::IoPayload::Text(text) => RewritingSnapshot::parse_dsl(&text).unwrap(),
            store::io_schema::IoPayload::Binary(bytes) => RewritingSnapshot::decode_pack(&bytes).unwrap(),
        });
        assert_full(&actual, &expected)
    }
}

#[test]
fn sqlite_snapshot_rewriting_composed_child_retains_actual_rich_graph_fields() {
    use semio_framework_value::{DslValue, FromValue, Number, ToValue};
    use semio_os_kernel::{os_store::serialization::ArtifactSqliteSnapshotHost, sqlite_snapshot::*};
    use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
    fn read(value: &serde_json::Value) -> DslValue {
        match value {
            serde_json::Value::Object(fields) if fields.len() == 1 && fields.contains_key("bits") => {
                DslValue::Number(Number::Float(f64::from_bits(u64::from_str_radix(fields["bits"].as_str().unwrap(), 16).unwrap())))
            }
            serde_json::Value::Object(fields) => DslValue::object(fields.iter().map(|(key, value)| (key.clone(), read(value)))),
            serde_json::Value::Array(values) => DslValue::Array(values.iter().map(read).collect()),
            value => DslValue::from(value),
        }
    }
    fn view(value: &DslValue) -> serde_json::Value {
        match value {
            DslValue::Number(Number::Float(value)) => serde_json::json!({"bits":format!("{:016x}",value.to_bits())}),
            DslValue::Number(Number::UInt(value)) => serde_json::json!(value),
            DslValue::Number(Number::Int(value)) => serde_json::json!(value),
            DslValue::Null => serde_json::Value::Null,
            DslValue::Bool(value) => serde_json::json!(value),
            DslValue::String(value) => serde_json::json!(value),
            DslValue::Bytes(value) => serde_json::json!(value),
            DslValue::Array(values) => serde_json::Value::Array(values.iter().map(view).collect()),
            DslValue::Object(fields) => serde_json::Value::Object(fields.iter().map(|(key, value)| (key.clone(), view(value))).collect()),
        }
    }
    let vector: serde_json::Value = serde_json::from_str(runtime_fixture_text("../../🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌳️typed/🔣️.json")).unwrap();
    let expected = &vector["childSnapshot"];
    let snapshot = SemioGraphSnapshot::from_value(read(expected)).unwrap();
    assert_eq!(view(&ToValue::to_value(&snapshot)), *expected);
    let mut callback = |_| true;
    let mut control = SqliteSnapshotControl::new(&mut callback, SqliteDatabaseLimits::default());
    let database = original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(), &mut |_| true, |control| snapshot.to_sqlite_database(control)).unwrap();
    let restored = original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(), &mut |_| true, |control| SemioGraphSnapshot::from_sqlite_database(&database, control)).unwrap();
    assert_eq!(view(&ToValue::to_value(&restored)), *expected);
    for encoding in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
        let mut payload = None;
        original_owners::with_encoding(|native_owner| restored.encode_sqlite_snapshot_native(encoding, &mut control, native_owner, &mut payload)).result.unwrap_or_else(|_| panic!("child snapshot encoding turn failed"));
        let payload = payload.expect("encoded child snapshot").unwrap_or_else(|_| panic!("child snapshot encoding failed"));
        let mut output = None;
        original_owners::with_decoding(|native_owner| SemioGraphSnapshot::decode_sqlite_snapshot_native(&payload, &mut control, native_owner, &mut output)).result.unwrap_or_else(|_| panic!("child snapshot decoding turn failed"));
        let output = output.expect("decoded child snapshot").unwrap_or_else(|_| panic!("child snapshot decoding failed"));
        assert_eq!(view(&ToValue::to_value(&output)), *expected);
    }
}

mod populated_public_owner {
    use crate::standards::v1::subsets::any::io::sqlite::snapshot::tests::*;
    use semio_plugin_reactor_app::__semio_dispatch_PluginApp;
    use semio_plugin::plugin_app_close_prelude::*;
    semio_framework_dispatch_macros::dyn_enum_close! {
        /// ♻️ Actual two Rewriting declared app wrappers close public persistence.
        pub(crate) enum RewritingArtifactApps: PluginApp {
            RewritingEditor(VcsArtifactApp<EditorApp<crate::editor::rewriting::TrinityRewritingPlayApp>,semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>),
            RewritingViewer(VcsArtifactApp<ViewerApp<crate::viewer::rewriting::TrinityRewritingViewer>,semio_s_artifact_stdio_semio_graph_member::SemioGraphMember>),
        }
    }
    #[semio_framework_async_macros::async_test]
    async fn sqlite_snapshot_rewriting_populated_actual_app_public_both_forms_independent_child_edit(){
        use {semio_framework_artifact_reference::ArtifactDialect,store::io::io_mechanism::io_export_sqlite_snapshot,store::io::io_mechanism::io_import_sqlite_snapshot,store::io::io_mechanism::io_route};
        use store::io_schema::{IoFidelity,SQLITE_SNAPSHOT};use store::sqlite_snapshot::*;use std::{io::Write,process::{Command,Stdio}};
        let _plugin=semio_plugin::PluginBuilder::<_, RewritingArtifactApps>::new("trinity").label(semio_plugin::LocalizedLabel::native("Rewriting SQLite owner", "Umschreibungs-SQLite-Eigentümer")).version("0.1.0").package_id("semio:trinity").declare_artifact(crate::standards::v1::subsets::any::registration::artifact::<RewritingArtifactApps>()).try_build().unwrap();
        let dialect=ArtifactDialect{artifact_kind:"s.trinity.rewriting".into(),standard:"1".into(),subset:"*".into()};let sqlite=ArtifactDialect::from(SQLITE_SNAPSHOT);
        for route in[io_route(&dialect,&sqlite,1).await.unwrap().value,io_route(&sqlite,&dialect,1).await.unwrap().value]{assert_eq!(route.hops.len(),1);assert_eq!(route.fidelity,IoFidelity::Exact);}
        for word in words(){let expected=Owned::new(full(word));for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{
            let bytes=async{let original_file_dialect=&dialect;let original_file_input=&*expected;let original_file_encoding=encoding;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_decoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap().value;
            let before=Owned::new(async{let original_file_dialect=&dialect;let original_file_input=&bytes;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<RewritingSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value);assert_full(&before,&expected);assert_eq!(before.encode_pack_with(&store::PackEncodeOptions::default()).unwrap(),expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap());assert_eq!(before.print_dsl(),expected.print_dsl());
            let script=r#"import{Database}from'bun:sqlite';const c=JSON.parse(process.argv[1]);const d=Database.deserialize(await Bun.stdin.bytes(),{safeIntegers:true});if(d.query('PRAGMA integrity_check').get().integrity_check!=='ok'||d.query('PRAGMA foreign_key_check').all().length)throw Error('integrity');if(d.query('SELECT COUNT(*) AS n FROM sqlite_schema WHERE type=\'table\'').get().n!==20n)throw Error('all19domainTablesPlusMetadata');const row=d.query('SELECT g.name,g.query FROM rewriting_document r JOIN jack_document g ON g.id=r.working_graph_id').get();if(row.name!==c.workingGraph.name||row.query!==c.workingGraph.query)throw Error('literalRichChild');const m=d.query('SELECT * FROM semio_snapshot').get();if(JSON.stringify(Object.keys(m))!==JSON.stringify(['id','artifact_kind','standard','subset','schema_version','native_encoding'])||m.id!==1n||m.schema_version!==1n)throw Error('completePublicMetadata');if(m.artifact_kind!=='s.trinity.rewriting'||m.standard!=='1'||m.subset!=='*'||m.native_encoding!==process.argv[2])throw Error('metadata');d.query('UPDATE jack_document SET name=?').run('independent Ω\u0000graph');await Bun.write(Bun.stdout,d.serialize());d.close();"#;
            let mut child=Command::new("bun").args(["--eval",script,&laws()["nativeCase"].to_string(),encoding.as_str()]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(&bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));let actual=Owned::new(async{let original_file_dialect=&dialect;let original_file_input=&output.stdout;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|io_import_sqlite_snapshot::<RewritingSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value);let mut literal=full(word);literal.working_graph.name="independent Ω\0graph".into();let literal=Owned::new(literal);assert_full(&actual,&literal);assert_eq!(actual.encode_pack_with(&store::PackEncodeOptions::default()).unwrap(),literal.encode_pack_with(&store::PackEncodeOptions::default()).unwrap());assert_eq!(actual.print_dsl(),literal.print_dsl());
        }}
    }
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
