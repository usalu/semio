import copy
# 5 kinds and registries, appended at the end
p=M+'🦀️.rs'; t=rd(p); m=re.search(r'(pub const KINDS: [^\n]*\n(?:    "[^"]+",\n)+)\];',t); assert m; t=t.replace(m[1],m[1]+''.join(f'    "{k}",\n' for k,*_ in L)); wr(p,t)
p=S+'🔮️oracles/🔣️.json'; d=J(p); cat=d['mutationCatalogs'][0]; man=d['mutationManifests'][0]['mutations']; mv=next(v for v in cat['vectors'] if v['mutationId']==MK); mm=next(v for v in man if v['id']==MK)
for k,dr,p_,_ in L:
    r=lambda o:json.loads(ren(json.dumps(o,ensure_ascii=False),k,dr,p_)); cat['vectors'].append(r(mv)); cat['kinds'].append(k); man.append(r(mm))
next(v for v in cat['vectors'] if v['mutationId']=='change-site-s-ap-r')['scenarios'].append({'id':'change-site-s-ap-r-stated-zero','directoryName':'0️⃣️stated-zero'}); wr(p,json.dumps(d,ensure_ascii=False,indent=2)+'\n')
p=M+'🔣️.json'; d=J(p); o=next(v for v in d['oneOf'] if v['$ref'].endswith('/'+MK+'/schema.json')); d['oneOf']+=[json.loads(json.dumps(o).replace(MK,k)) for k,*_ in L]; wr(p,json.dumps(d,ensure_ascii=False,indent=2)+'\n')
for v in('v1','v2'):
    p=f'{ROOT}/{NORM}🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-{v}/🔣️.json'; d=J(p); R=d['rows']; at=max(i for i,r in enumerate(R) if r['artifact']=='🫨️en1998')+1
    R[at:at]=[json.loads(json.dumps(r,ensure_ascii=False).replace('🏭️vdi3805','🫨️en1998')) for r in R if r['artifact']=='🏭️vdi3805' and 'stated-zero' in r['kind']]; wr(p,json.dumps(d,ensure_ascii=False,indent=2)+'\n')
p=f'{ROOT}/🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/📕️norm.json'; t=rd(p).split('\n'); u=U+'mutation/'
for k,dr,*_ in L:
    l=f'    "{u}{k}/schema.json": "{NORM}🗿️artifacts/{EN}🧬️schema/🧬️mutations/{dr}/🧬️schema/🔣️.json",'; i=next(i for i,q in enumerate(t) if q.startswith('    "'+u) and q>l); t.insert(i,l)
json.loads('\n'.join(t)); wr(p,'\n'.join(t))
p=A+'🫨️en1998/Cargo.lock'; t=rd(p)
for n in('mut-buildings-site','mutations'):
    m=re.search(rf'name = "semio-s-artifact-norm-en1998-{n}"\n.*?\n\]',t,re.S); q=m[0].split('\n'); w=' "semio-s-plugin-norm-compliance",'; assert w not in q; i=next(i for i,l in enumerate(q) if l.startswith(' "') and l>w or l==']'); q.insert(i,w); t=t.replace(m[0],'\n'.join(q))
wr(p,t)
ed(M+'📦️packages/🦀️rust/Cargo.toml',('[dependencies]\n','[dependencies]\nsemio-s-plugin-norm-compliance = { workspace = true }\n'))
# 6 edit rules
p=M+'🧭️edit-rules/🦀️.rs'
ed(p,('use semio_s_artifact_norm_en1998_model::En1998Snapshot;\n','use semio_s_artifact_norm_en1998_model::{zero_paths, En1998Snapshot};\nuse semio_s_artifact_norm_en1998_mut_buildings_site::{change_stated_zero::ChangeStatedZero, remove_stated_zero::RemoveStatedZero, BuildingsSiteMutation};\nuse semio_s_plugin_norm_compliance::{stated_entry, statement_edit, AnnexChoice, StatementEdit};\n'),
('''/// 🎯️ Resolves an editor edit into concrete kind mutations: row-id removals by [`ID_REMOVALS`], every other path through [`EDIT_RULES`].
pub fn resolve_edit(document: &En1998Snapshot, edit: &NormEdit) -> Result<Vec<En1998Mutation>, String> {
''','''/// 0️⃣ States that the 0 of an entry is meant (`<entry>.statedZero` set to the reason), or withdraws the statement (blank text, null, or its row in `statedZeros` removed); `None` when `edit` is about something else.
fn resolve_statement(document: &En1998Snapshot, edit: &NormEdit) -> Option<Result<En1998Mutation, String>> {
    let resolved = match edit {
        NormEdit::SetField { path, value } => statement_edit(path, value, document.stated(), zero_paths(document.annex), &document.zero_entries())?.map_err(|copy| format!("{} / {}", copy.en, copy.de)),
        NormEdit::RemoveItem { path, index } if path == "statedZeros" => document.stated().get(*index).map(|statement| StatementEdit::Withdraw(statement.path.clone())).ok_or_else(|| "unknown stated zero".to_string()),
        _ => return None,
    };
    Some(resolved.map(|resolved| {
        En1998Mutation::BuildingsSite(match resolved {
            StatementEdit::State(statement) => BuildingsSiteMutation::ChangeStatedZero(ChangeStatedZero { path: statement.path, new_reason: statement.reason }),
            StatementEdit::Withdraw(path) => BuildingsSiteMutation::RemoveStatedZero(RemoveStatedZero { path }),
        })
    }))
}

/// 🖊️ Whether `path` has an editor setter: a leaf of [`EDIT_RULES`], or the statement of an entry that can be 0.
pub fn can_set_field(path: &str) -> bool {
    stated_entry(zero_paths(AnnexChoice::De), path).is_some() || EDIT_RULES.can_set_field(path)
}

/// ➖️ Whether the list or row at `path` loses rows in the editor.
pub fn can_remove_item(path: &str) -> bool {
    path == "statedZeros" || EDIT_RULES.can_remove_item(path, ID_REMOVALS.iter().map(|rule| rule.path))
}

/// 🎯️ Resolves an editor edit into concrete kind mutations: statements about zeros first, then row-id removals by [`ID_REMOVALS`], every other path through [`EDIT_RULES`].
pub fn resolve_edit(document: &En1998Snapshot, edit: &NormEdit) -> Result<Vec<En1998Mutation>, String> {
    if let Some(statement) = resolve_statement(document, edit) {
        return statement.map(|mutation| vec![mutation]);
    }
'''))
ed(M+'🦀️.rs',('pub use edit_rules::{resolve_edit, EDIT_RULES, ID_REMOVALS};','pub use edit_rules::{can_remove_item, can_set_field, resolve_edit, EDIT_RULES, ID_REMOVALS};'),('mod kinds_catalog;\n','mod kinds_catalog;\n\n#[cfg(test)]\n#[path = "🧪️tests/🔬️stated-zeros/🦀️.rs"]\nmod stated_zero_tests;\n'))
R='semio_s_artifact_norm_en1998_mutations::'
ed(S+'✏️editor/🏷️field-meta/🦀️.rs',(R+'EDIT_RULES.can_set_field(path)',R+'can_set_field(path)'),(R+'EDIT_RULES.can_remove_item(path, '+R+'ID_REMOVALS.iter().map(|rule| rule.path))',R+'can_remove_item(path)'),
 ('    ("placements", m!("Placements", "Platzierungen")),\n','    ("statedZeros", m!("Stated zeros", "Bestätigte Nullen")),\n    ("statedZeros[].path", m!("Entry", "Eintrag")),\n    ("statedZeros[].reason", m!("Reason", "Begründung")),\n    ("placements", m!("Placements", "Platzierungen")),\n'))
ed(S+'✏️editor/🦀️.rs',(R+'EDIT_RULES.can_set_field(path)',R+'can_set_field(path)'),('        inspection_panel::BODY_INSPECTION => inspection_panel::render(&host, selected.as_deref(), view_state.locale, Some(CONTROLLER_ID)),\n','''        inspection_panel::BODY_INSPECTION => {
            let panel = inspection_panel::render(host, selected.as_deref(), view_state.locale, Some(CONTROLLER_ID));
            match semio_plugin::app::artifact_render_publication_revision(doc) {
                Ok(revision) => panel.and_then(|panel| inspection_panel::with_stated_zeros(panel, host, selected.as_deref(), view_state.locale, revision)),
                Err(_) => panel,
            }
        }
'''))
p=S+'✏️editor/📌️panels/🔍️inspection/🦀️.rs'
ed(p,('use semio_plugin::PanelGroup;\n','use semio_plugin::{BuiltNode, PanelGroup, UiAssemblyResult, UiPublicationRevision};\nuse semio_s_artifact_norm_en1998_model::zero_paths;\nuse semio_s_plugin_norm_app_surface::stated_zero_field::{fields, StatedZeroField};\n'),('semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>','UiAssemblyResult<BuiltNode>'),
('controller_id)\n}\n//#endregion 🔖️Render','''controller_id)
}

/// 0️⃣ The acceleration of 0 an author can state at the shown check, and every statement about the site at a check of the site.
pub fn stated_zero_fields(host: &NormHost<En1998Family>, selected_check_id: Option<&str>) -> Vec<StatedZeroField> {
    let (document, checks) = (host.document(), &host.report().checks);
    let check = selected_check_id.map_or_else(|| checks.first(), |id| checks.iter().find(|check| check.id == id));
    let about_site = check.is_some_and(|check| check.subject.path.starts_with("site."));
    fields(check, document.stated(), zero_paths(document.annex), |path| about_site && path.starts_with("site."))
}

/// ✏️ The inspection of a check with the fields that state its zeros below it.
pub fn with_stated_zeros(panel: BuiltNode, host: &NormHost<En1998Family>, selected_check_id: Option<&str>, locale: semio_ui_locale::Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let mut parts = vec![panel];
    parts.extend(semio_s_plugin_norm_app_surface::stated_zero_field::render(stated_zero_fields(host, selected_check_id), locale, revision)?);
    if parts.len() == 1 {
        return parts.pop().ok_or_else(|| semio_s_plugin_norm_app_surface::ui_error("ui.node.children"));
    }
    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(parts)
}
//#endregion 🔖️Render'''))
p=S+'✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs'; t=rd(p); mk='/// 🪟️ The request of the window'; t=sub(t,mk,'''/// 0️⃣ The open zone exemption offers its entry; once stated, the reason stands there, and saving an empty text opens the check again.
#[test]
fn an_open_zone_is_stated_and_withdrawn_where_its_check_is_shown() {
    use semio_framework_value::DslValue;
    use semio_s_artifact_norm_en1998_model::En1998Snapshot;
    use semio_s_artifact_norm_en1998_mutations::{apply_en1998_mutation, resolve_edit};
    use semio_s_plugin_norm_compliance::{CheckStatus, STATED_ZERO_FIELD};
    let document = En1998Snapshot { stated_zeros: None, ..En1998Snapshot::low_seismicity() };
    let (row, entry) = ("en1998.site.zone0", "site.sApR");
    let shown = |document: &En1998Snapshot| {
        let mut host = NormHost::<En1998Family>::live(document.clone(), &live());
        host.evaluate();
        let status = host.report().checks.iter().find(|check| check.id == row).expect("zone row").status;
        (status, stated_zero_fields(&host, Some(row)).into_iter().map(|field| (field.entry, field.reason)).collect::<Vec<_>>())
    };
    let written = |document: &En1998Snapshot, reason: &str| {
        let steps = resolve_edit(document, &semio_s_plugin_norm_app_surface::NormEdit::SetField { path: format!("{entry}{STATED_ZERO_FIELD}"), value: DslValue::String(reason.into()) }).expect("edit");
        steps.iter().fold(document.clone(), |document, step| apply_en1998_mutation(&document, step).expect("applied").0)
    };
    assert_eq!(shown(&document), (CheckStatus::UnverifiedBasis, vec![(entry.to_owned(), String::new())]));
    let stated = written(&document, "Seismic zone map");
    assert_eq!(shown(&stated), (CheckStatus::NotApplicable, vec![(entry.to_owned(), "Seismic zone map".to_owned())]));
    assert_eq!(written(&stated, ""), document);
}

'''+mk); wr(p,t)
# 7 text and JSON import
p=S+'🚪️io/📝️text/📸️snapshot/🦀️.rs'; t=rd(p)
t=sub(t,'JsonMemberPolicy::Reject).map_err(|error| error.to_string())\n','JsonMemberPolicy::Reject).map_err(|error| error.to_string()).and_then(importable)\n'); t=sub(t,'::parse_dsl(text).map_err(|error| format!("{error:?}"))\n}\n','''::parse_dsl(text).map_err(|error| format!("{error:?}")).and_then(importable)
}

/// 🛂️ Refuses a document whose stated zeros are not in their one written form, with the reason in English and German.
fn importable(snapshot: En1998Snapshot) -> Result<En1998Snapshot, String> {
    snapshot.import_refusal().map_or(Ok(snapshot), |reason| Err(format!("{} / {}", reason.en, reason.de)))
}
'''); wr(p,t)
# 8 sqlite
ed(Q+'🗄️.sql',)if False else None
t=rd(Q+'🗄️.sql'); wr(Q+'🗄️.sql',t.rstrip('\n')+'\nCREATE TABLE en1998_stated_zero (id INTEGER PRIMARY KEY,document_id INTEGER NOT NULL REFERENCES en1998_document(id),ordinal INTEGER NOT NULL CHECK(ordinal>=0),path TEXT NOT NULL,reason TEXT NOT NULL);'+('\n' if t.endswith('\n') else ''))
p=Q+'🦀️.rs'; t=rd(p); t=sub(t,'const TABLE_COUNT: usize = 33;','const TABLE_COUNT: usize = 34;')
t=sub(t,'''                out.insert_float("en1998_case_text", &[Cell::Integer(id), ordinal(index)?, Cell::Text(&text.id), Cell::Text(&text.value)], &[])?;
            }
        }
''','''                out.insert_float("en1998_case_text", &[Cell::Integer(id), ordinal(index)?, Cell::Text(&text.id), Cell::Text(&text.value)], &[])?;
            }
        }
        for (position, statement) in self.stated().iter().enumerate() {
            out.insert_float("en1998_stated_zero", &[Cell::Integer(1), ordinal(position)?, Cell::Text(&statement.path), Cell::Text(&statement.reason)], &[])?;
        }
''')
t=sub(t,'self.joints.len(),self.cases.len()]{rows=add','self.joints.len(),self.cases.len(),self.stated().len()]{rows=add'); t=sub(t,'  for a in &self.tank_shell_assessments{bound.add(16384)?;','  for statement in self.stated(){bound.add(16384)?;for text in [&statement.path,&statement.reason]{bound.repeated(text.len(),24)?;}}\n  for a in &self.tank_shell_assessments{bound.add(16384)?;')
t=sub(t,'joints:Vec::new(),cases:Vec::new()}','joints:Vec::new(),cases:Vec::new(),stated_zeros:None}')
l='''            label_de: reconstruct_text(control, row.text(5)?)?, entry_id: reconstruct_text(control, row.text(6)?)?, numbers, texts,
        });
    }
'''; t=sub(t,l,l+'''    let statement_rows = entities(database, "en1998_stated_zero", 5, &[], control)?;
    let statement_groups = groups(&statement_rows, &documents, control)?;
    let mut stated: Vec<StatedZero> = Vec::new();
    for row in siblings(&statement_groups, 1) {
        checkpoint(control, stated.len(), statement_rows.len())?;
        stated.push(StatedZero { path: reconstruct_text(control, row.text(3)?)?, reason: reconstruct_text(control, row.text(4)?)? });
    }
    snapshot.stated_zeros = (!stated.is_empty()).then_some(stated);
    if snapshot.import_refusal().is_some() {
        return Err(invalid("EN1998 stated zeros are not sorted and unique"));
    }
'''); t=sub(t,'StructuralModel, En1998Site','StructuralModel, StatedZero, En1998Site'); wr(p,t)
p=Q+'🛂️admission/🦀️.rs'; t=rd(p); t=sub(t,'fn count(root:&R)->Result<usize,ValueError>{let mut rows=2;','fn statements(root:&R)->Result<&[F],ValueError>{match root.get(24){None|Some(F::Absent)=>Ok(&[]),Some(value)=>n::list(value)}}\nfn count(root:&R)->Result<usize,ValueError>{let mut rows=n::add(2,statements(root)?.len())?;')
t=sub(t,' Ok(())\n}\n/// 🛂️',' for (index, statement) in statements(root)?.iter().enumerate() {\n     n::entity(out, "en1998_stated_zero", 1, index, &n::cells(n::record(statement)?, [Text(0), Text(1)])?, &[])?;\n }\n Ok(())\n}\n/// 🛂️')
fu=re.search(r'^use .*FieldValue as F.*;$|^use .* as F[,;}].*$',rd(V+'🚪️io/🪶️sqlite/📸️snapshot/🛂️admission/🦀️.rs'),re.M); print('F import',fu and fu[0]); t=sub(t,'use semio_framework_dsl_record::RecordValue as R;\n','use semio_framework_dsl_record::{FieldValue as F, RecordValue as R};\n'); wr(p,t)
p=Q+'🟦️.ts'; t=rd(p); t=sub(t,'  }\n }\n return out.finish();\n','''  }
 }
 for (const [index, statement] of (snapshot.statedZeros ?? []).entries()) {
  await write(out,"en1998_stated_zero",[1n,BigInt(index),statement.path,statement.reason],[],options);
 }
 return out.finish();
''')
t=sub(t,' await artifactSqliteCheckpoint(options,"reconstructSnapshot",1,1);return snapshot;\n''',''' const statementRows = await entities(tables[33]!,5,[],options);
 const stated: StatedZero[] = [];
 for (const row of (await groups(statementRows,documents,options)).get(1n) ?? []) {
  await checkpoint(options,stated.length,statementRows.size);
  stated.push({path:artifactSqliteText(row,3),reason:artifactSqliteText(row,4)});
 }
 if (stated.some((row,index) => index > 0 && stated[index - 1]!.path >= row.path)) throw Error("EN1998 stated zeros are not sorted and unique");
 if (stated.length > 0) snapshot.statedZeros = stated;
 await artifactSqliteCheckpoint(options,"reconstructSnapshot",1,1);return snapshot;
'''); t=sub(t,'import type {CaseNumber,CaseRow,StructuralModel,','import type {CaseNumber,CaseRow,StatedZero,StructuralModel,'); wr(p,t)
ed(Q+'🧪️tests/🧫️fixtures/📐️coverage.json',('"tableCount": 33','"tableCount": 34'),('    "case_text"\n','    "case_text",\n    "stated_zero"\n'))
p=Q+'🧪️tests/🧫️fixtures/🔣️.json'; d=J(p); t=rd(p); assert json.dumps(d,ensure_ascii=False,indent=2)+'\n'==t or print('sqlite fixture has its own style'); m=re.search(r'\n\}\n?$',t); t=t[:m.start()]+',\n  "statedZeros": [\n    { "path": "site.aGr", "reason": "任意\\u0000" },\n    { "path": "site.sApR", "reason": "世界" }\n  ]'+t[m.start():]; json.loads(t); wr(p,t)
p=Q+'🧪️tests/🟦️.ts'; t=rd(p); a='const expected={...ownedFixture(),buildings:[]'; t=sub(t,a,'const {statedZeros:_,...held}=ownedFixture(),expected={...held,buildings:[]'); wr(p,t)
p=Q+'🧪️tests/🦀️.rs'; t=rd(p); t=sub(t,'let mut empty=snapshot;empty.buildings.clear();','let mut empty=snapshot;empty.stated_zeros=None;empty.buildings.clear();'); wr(p,t)
exec(rd(os.path.join(os.path.dirname(os.path.abspath(__file__)),'stated3.py')))
