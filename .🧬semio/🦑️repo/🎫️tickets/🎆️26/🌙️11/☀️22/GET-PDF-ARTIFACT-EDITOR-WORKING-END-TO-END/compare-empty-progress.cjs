const a = require('node:assert/strict');
const f = require('node:fs');
const p = require('node:path');
const {spawnSync} = require('node:child_process');
const {DatabaseSync} = require('node:sqlite');

const panel = f.readFileSync(p.join(process.argv[2], '🗂️panels', '🦀️.rs'), 'utf8');
const branches = panel.match(/^    match report \{(?=\r?\n        None)[\s\S]+?(?=^    let tree = tree\("pdf-compare", sections\)\?;)/m)?.[0];
a.ok(branches);
const cases = JSON.parse(f.readFileSync(p.join(__dirname, 'compare-empty-progress.json'), 'utf8'));
const db = new DatabaseSync(':memory:');
const oracle = db.prepare(`select case when ? = 'changed' then 'pdf-compare-entries'
  when ? = 'same' then 'pdf-compare-same' when ? then null
  when ? then 'pdf-compare-stale' else 'pdf-compare-empty' end as section`);
for (const row of cases) a.equal(oracle.get(row.report,row.report,Number(row.pending),Number(row.stale)).section, row.section, row.id);
db.close();

const source = [`
#![allow(dead_code,unused_variables)]
type UiAssemblyResult<T> = Result<T, ()>;
struct UiText;
impl UiText { fn clipped(_: &str)->Self{Self} }
mod ui {pub struct Label(pub super::UiText);}
enum DifferenceKind {Inserted, Deleted, Changed, PageAdded, PageRemoved}
struct Change {kind:DifferenceKind, page:Option<usize>, earlier_page:Option<usize>, before:String, after:String}
struct Report {changes:Vec<Change>, omitted:usize, active:Option<usize>}
impl Report {fn action_token(&self)->Option<&str>{None}}
fn section(_: &str, _: &str, mut rows: Vec<&'static str>)->UiAssemblyResult<&'static str>{Ok(rows.remove(0))}
fn plain(id: &'static str,_: &str)->UiAssemblyResult<&'static str>{Ok(id)}
fn tree_window_indexed_section(_: (),id: &'static str,_:ui::Label,_:bool,_:usize,
    _:impl FnMut(usize)->UiAssemblyResult<&'static str>)->UiAssemblyResult<&'static str>{Ok(id)}
fn arguments(_: &[(&str,&str)], _:&[(&str,f64)])->UiAssemblyResult<()>{Ok(())}
fn item_with_selection(_: &str,_:&str,_:&str,_:&str,_:(),_:Option<bool>)->UiAssemblyResult<&'static str>{Ok("row")}
fn output(report: Option<&Report>, pending: bool, stale: bool)->UiAssemblyResult<Option<&'static str>> {
    let (title, windows, controller_id) = ("", (), "");
    let label = |en: &'static str, _: &'static str| en;
    let mut sections = Vec::new();
`,branches,`
    Ok(sections.first().copied())
}
fn main(){
    let same=Report{changes:Vec::new(),omitted:0,active:None};
    let changed=Report{changes:vec![Change{kind:DifferenceKind::Changed,page:Some(0),earlier_page:None,before:String::new(),after:String::new()}],omitted:0,active:None};
`,...cases.map(row=>`assert_eq!(output(${row.report ? 'Some(&'+row.report+')' : 'None'},${row.pending},${row.stale}).unwrap(),${row.section ? 'Some('+JSON.stringify(row.section)+')' : 'None'},${JSON.stringify(row.id)});`),
'}'].join('\n');
const generated = p.join(__dirname,'🗑️generated');
const rs = p.join(generated,'compare-empty-progress.rs');
const exe = p.join(generated,process.platform==='win32'?'compare-empty-progress.exe':'compare-empty-progress');
f.writeFileSync(rs,source);
a.equal(spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',rs,'-o',exe],{stdio:'inherit'}).status,0);
a.equal(spawnSync(exe,[],{stdio:'inherit'}).status,0);
console.log(`${cases.length} exact Compare panel branch cases matched SQLite`);
