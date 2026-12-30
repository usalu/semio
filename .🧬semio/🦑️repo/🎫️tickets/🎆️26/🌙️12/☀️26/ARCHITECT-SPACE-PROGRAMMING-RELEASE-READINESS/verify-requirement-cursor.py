from pathlib import Path
import json
import re

root = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences")
source = (root / "🔀️adjacency-and-validation/🦀️.rs").read_text()
start = source.index("/// 🗂️ Reference membership")
end = source.index("/// 🩺️ Validates a plugin document", start)
actual = source[start:end]
entries = re.findall(r'\d+ => self\.program\.(\w+)\.get\(self\.row\)\.map\(\|row\| \("(\w+)", &row\.header\.id\)\),', actual)
fixture = json.loads((root / "🧪️tests/requirement-validation-cursor.json").read_text())
types = {'requirements':'Requirement','elements':'Element','functions':'Function','activities':'Activity','relationships':'Relationship','adjacencies':'Adjacency','processes':'Process','equipment':'Equipment','quantities':'Quantity','conflicts':'Conflict','status_records':'StatusRecord','validations':'Validation'}
fields = "\n".join(f"{field}: Vec<{types.get(field, 'Row')}>," for field, _ in entries)
reference_fixture = json.loads((root / '🧪️tests/reference-validation-cursor.json').read_text())
following_fixture = json.loads((root / '🧪️tests/following-validation-cursor.json').read_text())
genesis_fixture = json.loads((root / '🧪️tests/genesis-index-cursor.json').read_text())
genesis_codes = ','.join(json.dumps(value['code']) for value in genesis_fixture['expected'])
genesis_en = ','.join(json.dumps(value['en'], ensure_ascii=False) for value in genesis_fixture['expected'])
genesis_de = ','.join(json.dumps(value['de'], ensure_ascii=False) for value in genesis_fixture['expected'])
terminal_fixture = json.loads((root / '🧪️tests/terminal-validation-cursor.json').read_text())
terminal_codes = ','.join(json.dumps(value) for value in terminal_fixture['codes'])
terminal_en = ','.join(json.dumps(value, ensure_ascii=False) for value in terminal_fixture['messagesEn'])
terminal_de = ','.join(json.dumps(value, ensure_ascii=False) for value in terminal_fixture['messagesDe'])
following_codes = ','.join(json.dumps(value) for value in following_fixture['codes'])
following_en = ','.join(json.dumps(value, ensure_ascii=False) for value in following_fixture['messagesEn'])
following_de = ','.join(json.dumps(value, ensure_ascii=False) for value in following_fixture['messagesDe'])
reference_codes = ','.join(json.dumps(value) for value in reference_fixture['codes'])
reference_en = ','.join(json.dumps(value, ensure_ascii=False) for value in reference_fixture['messagesEn'])
reference_de = ','.join(json.dumps(value, ensure_ascii=False) for value in reference_fixture['messagesDe'])
codes = ",".join(json.dumps(code) for code in fixture["codes"])
messages_en = ",".join(json.dumps(value, ensure_ascii=False) for value in fixture["messagesEn"])
messages_de = ",".join(json.dumps(value, ensure_ascii=False) for value in fixture["messagesDe"])
out = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS/🗑️generated")
out.mkdir(exist_ok=True)
(out / "requirement-cursor.rs").write_text(f'''use std::collections::{{HashMap, HashSet}};
use std::fmt;
mod semio_framework_value {{
    #[derive(Debug)] pub struct ValueError;
    impl ValueError {{ pub fn invariant(_: &str) -> Self {{ Self }} }}
    pub mod retained_clone {{ #[derive(Default)] pub struct RetainedCloneProgress {{ pub copied_items: usize, pub copied_bytes: usize }} }}
}}
mod semio_framework_job {{
    use super::semio_framework_value::{{ValueError, retained_clone::RetainedCloneProgress}};
    #[derive(Clone,Copy)] pub struct Grant {{ pub maximum_items: usize, pub maximum_depth: usize, pub maximum_copy_bytes: usize }}
    pub struct Id(pub u64);
    pub struct StepContext<'a> {{ pub items: usize, pub depth: usize, pub fuel: u64, pub cancelled: bool, pub charged: usize, pub charged_bytes: usize, pub copy: usize, pub operation: u64, pub generation: u64, pub marker: std::marker::PhantomData<&'a ()> }}
    impl StepContext<'_> {{
        pub fn operation(&self) -> Id {{ Id(self.operation) }}
        pub fn generation(&self) -> Id {{ Id(self.generation) }}
        pub fn is_cancelled(&self) -> bool {{ self.cancelled }}
        pub fn should_yield(&self) -> bool {{ false }}
        pub fn retained_grant(&self) -> Grant {{ Grant {{ maximum_items: self.items, maximum_depth: self.depth, maximum_copy_bytes: self.copy }} }}
        pub fn fuel_remaining(&self) -> u64 {{ self.fuel }}
        pub fn consume_retained(&mut self, value: RetainedCloneProgress) -> Result<(), ValueError> {{ self.charged += value.copied_items; self.charged_bytes += value.copied_bytes; Ok(()) }}
        pub fn consume_fuel(&mut self, value: u64) {{ self.fuel -= value; }}
        pub fn charge_retained_item(&mut self, copy:usize, _:usize, _:usize) -> Result<bool,ValueError> {{ if self.fuel == 0 {{ return Ok(false); }} self.fuel-=1; self.charged+=1; self.charged_bytes+=copy; Ok(true) }}
        pub fn with_original_effect<R>(&mut self, _:Grant, run:impl FnOnce(&mut Self,&mut super::FakeEffect)->R)->Result<Option<(R,u128)>,ValueError> {{ let mut effect=super::FakeEffect; Ok(Some((run(self,&mut effect),1))) }}
    }}
}}
#[derive(Clone, Copy, Default)] pub struct RetirementDemand {{ pub copy_bytes: usize, pub depth: usize }}
pub struct FakeEffect;
pub struct ValidationNodeArena {{ id: u64, sealed: bool, rows: Vec<[usize; 6]> }}
impl ValidationNodeArena {{
 fn identity(&self)->u64 {{ self.id }} fn is_sealed(&self)->bool {{ self.sealed }}
 fn read_demand(&self,index:usize)->Result<(RetirementDemand,u64),semio_framework_value::ValueError> {{ if index>=self.rows.len() {{ return Err(semio_framework_value::ValueError); }} Ok((RetirementDemand {{copy_bytes:48,depth:1}},1)) }}
 fn read_step(&self,index:usize,_:&mut FakeEffect)->Result<(Option<[usize; 6]>,semio_framework_value::retained_clone::RetainedCloneProgress),semio_framework_value::ValueError> {{ Ok((self.rows.get(index).copied(),semio_framework_value::retained_clone::RetainedCloneProgress {{copied_items:1,copied_bytes:48}})) }}
}}
mod semio_ui_locale {{ #[derive(Clone, Copy)] pub enum Locale {{ En, De }} }}
fn localized(locale: semio_ui_locale::Locale, en: String, de: String) -> String {{ match locale {{ semio_ui_locale::Locale::En => en, semio_ui_locale::Locale::De => de }} }}
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)] pub struct EntityId(String);
impl fmt::Display for EntityId {{ fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {{ f.write_str(&self.0) }} }}
#[derive(Clone, Default)] struct Header {{ id: EntityId }}
struct Row {{ header: Header }}
#[derive(Clone, Default)] struct Element {{ header: Header, parent_id: Option<EntityId>, function_ids: Vec<EntityId>, activity_ids: Vec<EntityId>, user_profile_ids: Vec<EntityId>, adjacency_ids: Vec<EntityId>, quantity_ids: Vec<EntityId>, requirement_ids: Vec<EntityId> }}
#[derive(Clone, Default)] struct Function {{ header: Header, activity_ids: Vec<EntityId>, element_ids: Vec<EntityId>, dependencies: Vec<EntityId>, hierarchy_parent_id: Option<EntityId> }}
#[derive(Clone, Default)] struct Activity {{ header: Header, function_ids: Vec<EntityId>, adjacent_activities: Vec<EntityId>, user_profile_ids: Vec<EntityId>, equipment_ids: Vec<EntityId> }}
#[derive(Clone, Default)] struct Relationship {{ header: Header, source_id: EntityId, target_id: EntityId }}
#[derive(Clone, Default)] struct Adjacency {{ header: Header, element_a_id: EntityId, element_b_id: EntityId, source_relationship_id: Option<EntityId> }}
#[derive(Clone, Default)] struct Process {{ header: Header, actors: Vec<EntityId>, equipment_ids: Vec<EntityId>, element_ids: Vec<EntityId>, dependencies: Vec<EntityId> }}
#[derive(Clone, Default)] struct Equipment {{ header: Header, element_ids: Vec<EntityId>, activity_ids: Vec<EntityId> }}
#[derive(Clone, Default)] struct Quantity {{ header: Header, target_element_id: EntityId, related_requirement_ids: Vec<EntityId> }}
#[derive(Clone, Default)] struct Conflict {{ header: Header, entity_a_id: EntityId, entity_b_id: EntityId, decision_id: Option<EntityId> }}
#[derive(Clone, Default)] struct StatusRecord {{ header: Header, subject_id: EntityId }}
#[derive(Clone, PartialEq, Eq, Default)] enum ValidationStatus {{ #[default] Pending, Failed }}
#[derive(Clone, Default)] struct Validation {{ header: Header, subject_id: EntityId, result: ValidationStatus, corrective_actions: Vec<String> }}
#[derive(Default)] struct Single {{ id: EntityId }}
struct Trace {{ id: EntityId }}
#[derive(Clone, Default)] struct Requirement {{ header: Header, parent_requirement_id: Option<EntityId>, child_requirement_ids: Vec<EntityId>, stakeholder_ids: Vec<EntityId>, element_ids: Vec<EntityId>, function_ids: Vec<EntityId>, conflict_ids: Vec<EntityId>, risk_ids: Vec<EntityId>, superseded_by: Option<EntityId> }}
const ARCHITECT_PROGRAM_SCHEMA: &str = "architect.program";
#[derive(Default)] struct Meta {{ title: String }}
#[derive(Default)] pub struct ProgramSnapshot {{ schema: String, meta: Meta, {fields} project: Single, governance: Single, traces: Vec<Trace> }}
#[derive(Clone, Debug, PartialEq, Eq)] enum DiagnosticSeverity {{ Warning, Error }}
#[derive(Clone, Debug, PartialEq, Eq)] pub struct ProgramDiagnostic {{ severity: DiagnosticSeverity, code: String, message: String, entity_id: Option<EntityId>, register: Option<String> }}
{actual}
fn id(value: &str) -> EntityId {{ EntityId(value.into()) }}
fn main() {{
    let mut p = ProgramSnapshot::default();
    p.project.id = id("present"); p.governance.id = id("governance");
    let orphan = Requirement {{ header: Header {{ id: id("orphan") }}, ..Default::default() }};
    let linked = Requirement {{ header: Header {{ id: id("linked") }}, parent_requirement_id: Some(id("absent-parent")), child_requirement_ids: vec![id("absent-child")], stakeholder_ids: vec![id("present")], element_ids: vec![id("absent-element")], function_ids: vec![id("absent-function")], conflict_ids: vec![id("absent-conflict")], risk_ids: vec![id("absent-risk")], superseded_by: Some(id("absent-successor")) }};
    p.requirements = vec![orphan.clone(), linked];
    let index = validation_entity_index(&p);
    for (locale, expected) in [(semio_ui_locale::Locale::En, vec![{messages_en}]), (semio_ui_locale::Locale::De, vec![{messages_de}])] {{
      let mut cursor = RequirementValidationCursor::new(&index, locale); let mut diagnostics = Vec::new(); let mut steps = 0;
      while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ steps += 1; if let Some(row) = row {{ diagnostics.push(row); }} }}
      assert_eq!(steps, 10); assert_eq!(diagnostics.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), vec![{codes}]);
      assert_eq!(diagnostics.iter().map(|d| d.message.as_str()).collect::<Vec<_>>(), expected);
      assert!(matches!(cursor.step(), ValidationTraversalStep::Complete));
    }}
    drop(index); p.requirements = vec![orphan; 2000]; let index = validation_entity_index(&p);
    let mut cursor = RequirementValidationCursor::new(&index, semio_ui_locale::Locale::En); let mut steps = 0;
    while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ assert_eq!(row.unwrap().code, "requirement.orphan"); steps += 1; }}
    assert_eq!(steps, 2000);
    drop(cursor); drop(index);
    p.requirements.clear();
    p.elements.push(Element {{ header: Header {{ id: id("e") }}, parent_id: Some(id("m-parent")), function_ids: vec![id("present")], activity_ids: vec![id("m-activity")], user_profile_ids: vec![id("m-user")], adjacency_ids: vec![id("m-adjacency")], quantity_ids: vec![id("m-quantity")], requirement_ids: vec![id("m-requirement")] }});
    p.functions.push(Function {{ header: Header {{ id: id("f") }}, activity_ids: vec![id("m-activity")], element_ids: vec![id("m-element")], dependencies: vec![id("m-dependency")], hierarchy_parent_id: Some(id("m-parent")) }});
    p.activities.push(Activity {{ header: Header {{ id: id("a") }}, function_ids: vec![id("m-function")], adjacent_activities: vec![id("m-adjacent")], user_profile_ids: vec![id("m-user")], equipment_ids: vec![id("m-equipment")] }});
    let index = validation_entity_index(&p);
    for (locale, expected) in [(semio_ui_locale::Locale::En, vec![{reference_en}]), (semio_ui_locale::Locale::De, vec![{reference_de}])] {{
      let mut cursor = ReferenceValidationCursor::new(&index, locale); let mut diagnostics = Vec::new(); let mut steps = 0;
      while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ steps += 1; if let Some(row) = row {{ diagnostics.push(row); }} }}
      assert_eq!(steps, 18); assert_eq!(diagnostics.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), vec![{reference_codes}]);
      assert_eq!(diagnostics.iter().map(|d| d.message.as_str()).collect::<Vec<_>>(), expected);
      assert!(matches!(cursor.step(), ValidationTraversalStep::Complete));
    }}
    drop(index); p.elements = vec![Element::default(); 2000]; p.functions.clear(); p.activities.clear();
    let index = validation_entity_index(&p); let mut cursor = ReferenceValidationCursor::new(&index, semio_ui_locale::Locale::En); let mut steps = 0;
    while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ assert!(row.is_none()); steps += 1; }} assert_eq!(steps, 2000);
    drop(cursor); drop(index);
    p.elements = vec![Element {{ header: Header {{ id: id("element-present") }}, ..Default::default() }}];
    p.relationships = vec![Relationship {{ header: Header {{ id: id("rel") }}, source_id: id("m-source"), target_id: id("present") }}];
    p.adjacencies = vec![Adjacency {{ header: Header {{ id: id("adj") }}, element_a_id: id("present"), element_b_id: id("element-present"), source_relationship_id: Some(id("m-relationship")) }}];
    p.processes = vec![Process {{ header: Header {{ id: id("proc") }}, actors: vec![id("m-actor")], equipment_ids: vec![id("m-equipment")], element_ids: vec![id("m-element")], dependencies: vec![id("m-dependency")] }}];
    p.equipment = vec![Equipment {{ header: Header {{ id: id("equip") }}, element_ids: vec![id("m-element")], activity_ids: vec![id("m-activity")] }}];
    p.quantities = vec![Quantity {{ header: Header {{ id: id("qty") }}, target_element_id: id("m-element"), related_requirement_ids: vec![id("m-requirement")] }}];
    let index = validation_entity_index(&p);
    for (locale, expected) in [(semio_ui_locale::Locale::En, vec![{following_en}]), (semio_ui_locale::Locale::De, vec![{following_de}])] {{
      let mut cursor = FollowingValidationCursor::new(&index, locale); let mut diagnostics = Vec::new(); let mut steps = 0;
      while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ steps += 1; if let Some(row) = row {{ diagnostics.push(row); }} }}
      assert_eq!(steps, 18); assert_eq!(diagnostics.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), vec![{following_codes}]);
      assert_eq!(diagnostics.iter().map(|d| d.message.as_str()).collect::<Vec<_>>(), expected);
      assert!(matches!(cursor.step(), ValidationTraversalStep::Complete));
    }}
    drop(index);
    p.conflicts = vec![Conflict {{ header: Header {{ id: id("conflict") }}, entity_a_id: id("missing"), entity_b_id: id("missing"), decision_id: Some(id("missing-decision")) }}];
    p.status_records = vec![StatusRecord {{ header: Header {{ id: id("status") }}, subject_id: id("present") }}];
    p.validations = vec![Validation {{ header: Header {{ id: id("validation") }}, subject_id: id("missing-subject"), result: ValidationStatus::Failed, corrective_actions: vec![] }}];
    let index = validation_entity_index(&p);
    for (locale, expected) in [(semio_ui_locale::Locale::En, vec![{terminal_en}]), (semio_ui_locale::Locale::De, vec![{terminal_de}])] {{
      let mut cursor = TerminalValidationCursor::new(&index, locale); let mut diagnostics = Vec::new(); let mut steps = 0;
      while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ steps += 1; if let Some(row) = row {{ diagnostics.push(row); }} }}
      assert_eq!(steps, 10); assert_eq!(diagnostics.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), vec![{terminal_codes}]);
      assert_eq!(diagnostics.iter().map(|d| d.message.as_str()).collect::<Vec<_>>(), expected);
      assert!(matches!(cursor.step(), ValidationTraversalStep::Complete));
    }}
    drop(index);
    let mut p = ProgramSnapshot::default();
    p.schema = ARCHITECT_PROGRAM_SCHEMA.into(); p.meta.title = " \t ".into();
    p.project.id = id("project"); p.governance.id = id("governance");
    p.elements = vec![Element {{ header: Header {{ id: id("shared") }}, ..Default::default() }}, Element {{ header: Header {{ id: id("space") }}, ..Default::default() }}];
    p.requirements = vec![Requirement {{ header: Header {{ id: id("shared") }}, ..Default::default() }}, Requirement {{ header: Header {{ id: id("shared") }}, ..Default::default() }}];
    p.traces = vec![Trace {{ id: id("space") }}];
    for (locale, expected) in [(semio_ui_locale::Locale::En, vec![{genesis_en}]), (semio_ui_locale::Locale::De, vec![{genesis_de}])] {{
      let mut cursor = GenesisIndexCursor::new(&p, locale); let mut diagnostics = Vec::new(); let mut steps = 0;
      while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ steps += 1; if let Some(row) = row {{ diagnostics.push(row); }} }}
      assert_eq!(steps, 12); assert_eq!(diagnostics.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), vec![{genesis_codes}]);
      assert_eq!(diagnostics.iter().map(|d| d.message.as_str()).collect::<Vec<_>>(), expected);
      let mut index = match cursor.finish() {{ Ok(index) => index, Err(_) => panic!("completed index refused") }};
      let mut retire = 0; while !index.retire_step() {{ retire += 1; }} assert_eq!(retire, 6);
    }}
    for frontier in 0..12 {{
      let mut cursor = GenesisIndexCursor::new(&p, semio_ui_locale::Locale::En);
      for _ in 0..frontier {{ assert!(matches!(cursor.step(), ValidationTraversalStep::Inspected(_))); }}
      let mut cursor = match cursor.finish() {{ Err(cursor) => cursor, Ok(_) => panic!("partial index admitted") }};
      let mut retirement = 0; while !cursor.retire_step() {{ retirement += 1; assert!(retirement <= 6); }}
      assert!(matches!(cursor.step(), ValidationTraversalStep::Complete));
      assert!(cursor.finish().is_err());
    }}
    let mut large = ProgramSnapshot::default(); large.schema = ARCHITECT_PROGRAM_SCHEMA.into(); large.meta.title = "nonempty".into();
    large.project.id = id("project"); large.governance.id = id("governance");
    large.elements = (0..2000).map(|n| Element {{ header: Header {{ id: EntityId(format!("element-{{n}}")) }}, ..Default::default() }}).collect();
    let mut cursor = GenesisIndexCursor::new(&large, semio_ui_locale::Locale::En); let mut examined = 0;
    while let ValidationTraversalStep::Inspected(row) = cursor.step() {{ assert!(row.is_none()); examined += 1; }} assert_eq!(examined, 2004);
    let mut index = match cursor.finish() {{ Ok(index) => index, Err(_) => panic!("completed index refused") }};
    let mut retired = 0; while !index.retire_step() {{ retired += 1; }} assert_eq!(retired, 4002);
    drop(index);
    let owner = std::sync::Arc::new(large);
    let wrong = std::sync::Arc::new(ProgramSnapshot::default());
    let revision = [1u8; 32];
    let mut cx = semio_framework_job::StepContext {{ items: 0, depth: 1, fuel: 1, cancelled: false, charged: 0, charged_bytes: 0, copy: 1, operation: 9, generation: 3, marker: std::marker::PhantomData }};
    let mut rows = OwnedValidationEntityRows::new_funded(&owner, revision, &cx);
    assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::Pending));
    cx.items = 1; cx.depth = 0; assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::Pending));
    cx.depth = 1; cx.fuel = 0; assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::Pending));
    cx.fuel = 1; cx.cancelled = true; assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::Cancelled));
    cx.cancelled = false; assert!(matches!(rows.step_funded(&wrong, &revision, &mut cx).unwrap(), OwnedValidationRowStep::SourceRefused));
    cx.operation = 10; assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::SourceRefused)); cx.operation = 9;
    cx.generation = 4; assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::SourceRefused)); cx.generation = 3;
    assert_eq!(cx.charged, 0); assert_eq!(cx.fuel, 1);
    assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::Advanced(ValidationRowAdvance::SkippedRegister)));
    assert_eq!(cx.charged, 1); assert_eq!(cx.fuel, 0);
    for _ in 0..3 {{ cx.fuel = 1; assert!(matches!(rows.step_funded(&owner, &revision, &mut cx).unwrap(), OwnedValidationRowStep::Advanced(ValidationRowAdvance::SkippedRegister))); }}
    cx.fuel = 1; let address = match rows.step_funded(&owner, &revision, &mut cx).unwrap() {{ OwnedValidationRowStep::Advanced(ValidationRowAdvance::Row("elements", id, address)) => {{ assert_eq!(id.0, "element-0"); address }}, _ => panic!("expected element") }};
    cx.fuel = 1; assert!(matches!(rows.byte_funded(&wrong, &revision, address, 0, &mut cx).unwrap(), OwnedValidationByteStep::SourceRefused));
    cx.copy = 0; assert!(matches!(rows.byte_funded(&owner, &revision, address, 0, &mut cx).unwrap(), OwnedValidationByteStep::Pending));
    cx.copy = 1; assert!(matches!(rows.byte_funded(&owner, &revision, address, 0, &mut cx).unwrap(), OwnedValidationByteStep::Byte(Some(b'e'))));
    assert_eq!(cx.charged_bytes, 1);
    cx.fuel = 1; assert!(matches!(rows.byte_funded(&owner, &revision, address, 9, &mut cx).unwrap(), OwnedValidationByteStep::Byte(None)));
    assert_eq!(cx.charged_bytes, 1);
    assert!(rows.step(&wrong, &revision).is_err());
    assert!(rows.step(&owner, &[2u8; 32]).is_err());
    assert_eq!(rows.step(&owner, &revision).unwrap().unwrap().1.0, "element-1");
    let rows = match rows.release(&wrong) {{ Err(rows) => rows, Ok(()) => panic!("wrong owner released") }};
    assert_eq!(std::sync::Arc::strong_count(&owner), 2);
    assert!(rows.release(&owner).is_ok());
    assert_eq!(std::sync::Arc::strong_count(&owner), 1);
    let mut unicode = ProgramSnapshot::default(); unicode.elements.push(Element {{ header: Header {{ id: id("é") }}, ..Default::default() }});
    let unicode = std::sync::Arc::new(unicode); let mut rows = OwnedValidationEntityRows::new_funded(&unicode, revision, &cx);
    for _ in 0..4 {{ cx.fuel = 1; assert!(matches!(rows.step_funded(&unicode, &revision, &mut cx).unwrap(), OwnedValidationRowStep::Advanced(ValidationRowAdvance::SkippedRegister))); }}
    cx.fuel = 1; let address = match rows.step_funded(&unicode, &revision, &mut cx).unwrap() {{ OwnedValidationRowStep::Advanced(ValidationRowAdvance::Row(_, _, address)) => address, _ => panic!("expected unicode element") }};
    for (offset, expected) in [(0, Some(195)), (1, Some(169)), (2, None)] {{ cx.fuel = 1; match rows.byte_funded(&unicode, &revision, address, offset, &mut cx).unwrap() {{ OwnedValidationByteStep::Byte(value) => assert_eq!(value, expected), _ => panic!("expected byte") }} }}
    assert!(rows.release(&unicode).is_ok());
    let mut keys = ProgramSnapshot::default(); keys.project.id = id("");
    keys.elements = ["", "a", "ab", "ac", "abc", "é", "e"].into_iter().map(|value| Element {{ header: Header {{ id: id(value) }}, ..Default::default() }}).collect();
    keys.requirements = vec![Requirement {{ header: Header {{ id: id("req") }}, parent_requirement_id: Some(id("ab")), function_ids: vec![id("abc")], ..Default::default() }}];
    let keys = std::sync::Arc::new(keys); let mut cx = semio_framework_job::StepContext {{ items: 100, depth: 8, fuel: 100, cancelled: false, charged: 0, charged_bytes: 0, copy: 1024, operation: 9, generation: 3, marker: std::marker::PhantomData }};
    let source = OwnedValidationEntityRows::new_funded(&keys, revision, &cx); let m = usize::MAX;
    let arena = ValidationNodeArena {{ id: 1, sealed: true, rows: vec![[97,1,3,4,1,3],[98,m,2,4,2,3],[99,m,m,4,3,3],[195,4,m,m,m,0],[169,m,m,4,5,3]] }};
    for (row, first, element) in [(0,Some((60,0)),false),(1,Some((4,1)),true),(2,Some((4,2)),true),(3,Some((4,3)),true),(4,None,false),(5,Some((4,5)),true),(6,None,false)] {{
      let mut lookup = ValidationKeyLookup::new(&source,&arena,ValidationKeyAddress::Header(ValidationEntityAddress {{register:4,row}}),Some(0),Some((ValidationEntityAddress {{register:60,row:0}},false))).unwrap();
      let mut complete = false;
      for _ in 0..100 {{ cx.fuel=100; match lookup.step(&source,&keys,&arena,&mut cx).unwrap() {{ ValidationKeyLookupStep::Progress | ValidationKeyLookupStep::Pending => {{}}, ValidationKeyLookupStep::Missing => {{assert!(first.is_none());complete=true;break}}, ValidationKeyLookupStep::Found {{owner,element:found}} => {{assert_eq!(Some((owner.register,owner.row)),first);assert_eq!(found,element);complete=true;break}}, _ => panic!("lookup refused") }} }}
      assert!(complete);
    }}
    for (field, expected) in [(ValidationRequirementField::Parent, Some((4,2))), (ValidationRequirementField::Function, None)] {{
      let address = ValidationRequirementReferenceAddress {{ row:0, field, index:0 }};
      let mut lookup = ValidationKeyLookup::new(&source,&arena,ValidationKeyAddress::Requirement(address),Some(0),None).unwrap();
      let mut complete = false;
      for _ in 0..100 {{ cx.fuel=100; match lookup.step(&source,&keys,&arena,&mut cx).unwrap() {{ ValidationKeyLookupStep::Progress | ValidationKeyLookupStep::Pending => {{}}, ValidationKeyLookupStep::Missing => {{assert!(expected.is_none());complete=true;break}}, ValidationKeyLookupStep::Found {{owner,..}} => {{assert_eq!(Some((owner.register,owner.row)),expected);complete=true;break}}, _ => panic!("requirement lookup refused") }} }}
      assert!(complete);
    }}
    let replacement = ValidationNodeArena {{ id:2,sealed:true,rows:vec![] }}; let mut lookup = ValidationKeyLookup::new(&source,&arena,ValidationKeyAddress::Header(ValidationEntityAddress {{register:4,row:1}}),Some(0),None).unwrap();
    assert!(matches!(lookup.step(&source,&keys,&replacement,&mut cx).unwrap(),ValidationKeyLookupStep::SourceRefused));
    assert!(source.release(&keys).is_ok());
    println!("production cursors bilingual fixtures, source fencing, retirement frontiers and 2000-row cases passed");
}}
''')
