const fs=require('node:fs');const cp=require('node:child_process');
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/';
const ops=fs.readFileSync(base+'🖼️page/🧮️content-ops/🦀️.rs','utf8'),coords=fs.readFileSync(base+'🖼️page/🧭️geometry/🧭️coordinates/🦀️.rs','utf8'),doc=fs.readFileSync(base+'📄️document/🦀️.rs','utf8');
function get(source,name){const start=source.indexOf('pub fn '+name);if(start<0)throw Error('missing '+name);const open=source.indexOf('{',start);let depth=0;for(let i=open;i<source.length;i++){if(source[i]==='{')depth++;if(source[i]==='}'&&--depth===0)return source.slice(start,i+1)}throw Error('unterminated '+name)}
const common=['showing','show_with_explicit_line'].map(x=>get(ops,x)).join('\n');
const prep=ops.slice(ops.indexOf('pub fn replace_shown_text('),ops.indexOf('/// 🖊️ The show operator'));if(!prep.includes('pub struct PreparedTextReplacement'))throw Error('missing prepared helper');
const privateFn=name=>get(ops.replace('fn '+name,'pub fn '+name),name);
const original=prep+'\n'+[get(ops,'text_cursor_after'),privateFn('cursor_boundary'),privateFn('restore_cursor'),get(ops,'restyle_text'),privateFn('apply_text_style'),privateFn('styled_text_operators')].join('\n');
const candidate=fs.readFileSync(__dirname+'/replace-linear-candidate.rs','utf8');
const header=`
#![allow(dead_code, private_interfaces)]
type Fault=String;
fn fault(message:impl Into<String>)->Fault{message.into()}
#[derive(Clone,Debug,PartialEq)] enum PdfTextString{Text{text:String},Codes{codes:Vec<u32>}}
impl PdfTextString{fn text(value:&str)->Self{Self::Text{text:value.into()}}}
#[derive(Clone,Debug,PartialEq)] enum PdfTextArrayItem{Text{text:String},Adjust{amount:f64}}
#[derive(Clone,Debug,PartialEq)] enum PdfOp{
 EndText,BeginText,SetTextMatrix{matrix:[f64;6]},NextLine,MoveText{tx:f64,ty:f64},MoveTextSetLeading{tx:f64,ty:f64},
 NextLineShowText{text:PdfTextString},NextLineShowTextSpaced{word_spacing:f64,char_spacing:f64,text:PdfTextString},
 ShowText{text:PdfTextString},ShowTextArray{items:Vec<PdfTextArrayItem>},SetWordSpacing{spacing:f64},SetCharSpacing{spacing:f64},SetFont{name:String,size:f64},Other,
}
const PDF_CONTENT_MAXIMUM_OPERATORS:usize=1_000_000;
struct PagedListError{reason:String}
#[derive(Default)] struct PdfContent{pages:Vec<Vec<PdfOp>>}
impl PdfContent{fn try_push(&mut self, value:PdfOp)->Result<(),PagedListError>{if self.pages.last().is_none_or(|p|p.len()==4){self.pages.push(Vec::new())}self.pages.last_mut().unwrap().push(value);Ok(())}fn iter(&self)->impl Iterator<Item=&PdfOp>{self.pages.iter().flat_map(|p|p.iter())}}
#[derive(Clone)] struct TextPlacement{line:[f64;6],next_origin:(f64,f64),horizontal_scale:f64}
#[derive(Clone)] struct PageObject{end:usize,font:String,font_size:f64,text_placement:Option<Box<TextPlacement>>}
mod fonts { pub mod direction {pub fn is_directional(text:&str)->bool{text.chars().any(|c|('\u{590}'..='\u{8ff}').contains(&c))}}}
`;
const tests=`
fn obj(end:usize,line:[f64;6],scale:f64)->PageObject{PageObject{end,font:"F0".into(),font_size:10.0,text_placement:Some(Box::new(TextPlacement{line,next_origin:(12.0,0.0),horizontal_scale:scale}))}}
fn text(value:&str)->PdfTextString{PdfTextString::text(value)}
fn compare(ops:Vec<PdfOp>,edits:Vec<(PageObject,&str,&str)>){
 let mut old=ops.clone();let flags=next::cursor_restore_flags(ops.iter());let mut plans=Vec::new();let mut old_faults=0;let mut next_faults=0;
 for (object,value,font) in &edits {if old::replace_shown_text(&mut old,object,value,(*font).into()).is_err(){old_faults+=1;}}
 for (object,value,font) in &edits {match next::planned_text(&ops[object.end],object,value,(*font).into(),flags[object.end]){Ok(plan)=>plans.push((object.end,plan)),Err(_)=>next_faults+=1}}
 let actual=next::linear_emit(ops.iter(),plans).unwrap();assert_eq!(old_faults,next_faults);assert_eq!(old,actual);
 let mut planner=old::plan_page_replacements(ops.iter());let mut mounted=Vec::new();let mut faults=0;for (object,value,font) in &edits {match planner(object,value){Ok(plan)=>mounted.push((object.end,plan.into_operators(object,(*font).into()))),Err(_)=>faults+=1}}let got=old::apply_page_replacements(ops.iter(),mounted).unwrap();assert_eq!(old_faults,faults);assert_eq!(old,got.iter().cloned().collect::<Vec<_>>());
}
#[test] fn adjacent(){let m=[1.,0.,0.,1.,0.,0.];compare(vec![PdfOp::BeginText,PdfOp::ShowText{text:text("a")},PdfOp::ShowText{text:text("b")},PdfOp::EndText],vec![(obj(2,m,100.),"B","F0"),(obj(1,m,100.),"A","F0")]);}
#[test] fn quote_restyle(){let m=[1.,0.,0.,1.,0.,0.];compare(vec![PdfOp::BeginText,PdfOp::ShowText{text:text("a")},PdfOp::NextLineShowTextSpaced{word_spacing:2.,char_spacing:3.,text:text("b")},PdfOp::ShowText{text:text("c")},PdfOp::EndText],vec![(obj(2,m,100.),"B","F1"),(obj(1,m,100.),"A","F0")]);}
#[test] fn directional(){let m=[1.,0.,0.,1.,0.,0.];compare(vec![PdfOp::BeginText,PdfOp::ShowText{text:text("a")},PdfOp::ShowTextArray{items:vec![PdfTextArrayItem::Text{text:"b".into()}]},PdfOp::ShowText{text:text("c")},PdfOp::EndText],vec![(obj(2,m,100.),"אב","F0"),(obj(1,m,100.),"A","F0")]);}
#[test] fn refusal(){let m=[0.,0.,0.,0.,0.,0.];compare(vec![PdfOp::BeginText,PdfOp::ShowText{text:text("a")},PdfOp::ShowText{text:text("b")},PdfOp::EndText],vec![(obj(1,m,100.),"A","F1")]);}
#[test] fn public_restyle_unchanged(){let m=[1.,0.,0.,1.,0.,0.];let mut a=vec![PdfOp::BeginText,PdfOp::NextLineShowText{text:text("a")},PdfOp::ShowText{text:text("b")},PdfOp::EndText];let mut b=a.clone();let o=obj(1,m,100.);let paint=old::showing(&a[1],"new").unwrap();assert_eq!(old::restyle_text(&mut a,&o,paint.clone(),"F1".into(),13.),next::restyle_text(&mut b,&o,paint,"F1".into(),13.));assert_eq!(a,b);}
#[test] fn prepared_read_and_apply(){let m=[1.,0.,0.,1.,0.,0.];let mut a=vec![PdfOp::BeginText,PdfOp::ShowText{text:text("a")},PdfOp::MoveTextSetLeading{tx:1.,ty:2.},PdfOp::ShowText{text:text("b")},PdfOp::EndText];let before=a.clone();let object=obj(1,m,100.);let prepared=old::prepare_shown_text(&object,"A",|i|a.get(i)).unwrap();assert_eq!(a,before);prepared.apply(&mut a,&object,"F0".into());let mut expected=before;old::replace_shown_text(&mut expected,&object,"A","F0".into()).unwrap();assert_eq!(a,expected);assert!(old::prepare_shown_text(&obj(99,m,100.),"A",|i|a.get(i)).is_err());}
fn isolated_plan(op:&PdfOp, object:&PageObject, text:&str, font:String, required:bool)->Result<Vec<PdfOp>,Fault>{
 let marker=PdfOp::ShowText{text:PdfTextString::text("")};
 let mut local=vec![op.clone()];if required{local.push(marker);}
 let mut local_object=object.clone();local_object.end=0;
 old::replace_shown_text(&mut local,&local_object,text,font)?;
 if required {local.pop();}
 Ok(local)
}
#[test] fn isolated_existing_helper(){let m=[1.,0.,0.,1.,0.,0.];let mut op=vec![PdfOp::BeginText,PdfOp::NextLineShowTextSpaced{word_spacing:2.,char_spacing:3.,text:text("a")},PdfOp::ShowText{text:text("b")},PdfOp::EndText];let o=obj(1,m,100.);let p=isolated_plan(&op[1],&o,"A","F1".into(),true).unwrap();old::replace_shown_text(&mut op,&o,"A","F1".into()).unwrap();assert_eq!(&op[1..1+p.len()],p.as_slice());}
#[test] fn paged_iterator_contract(){struct Paged(Vec<PdfOp>);impl Paged{fn iter(&self)->impl DoubleEndedIterator<Item=&PdfOp>+ExactSizeIterator{self.0.iter()}}let p=Paged(vec![PdfOp::BeginText,PdfOp::EndText]);assert_eq!(next::cursor_restore_flags(p.iter()).len(),2);assert_eq!(next::linear_emit(p.iter(),vec![]).unwrap(),p.0);}
#[test] fn ignored_move_leading(){let m=[1.,0.,0.,1.,0.,0.];let ops=vec![PdfOp::BeginText,PdfOp::ShowText{text:text("a")},PdfOp::MoveTextSetLeading{tx:1.,ty:2.},PdfOp::ShowText{text:text("b")},PdfOp::EndText];let o=obj(1,m,100.);assert_eq!(old::text_cursor_after(&ops,&o),next::text_cursor_after(&ops,&o));}
#[test] fn duplicate_plan_refused(){let x=vec![PdfOp::BeginText];assert!(next::linear_emit(x.iter(),vec![(0,vec![]),(0,vec![])]).is_err());}
`;
const code=header+get(coords,'apply')+'\n'+get(coords,'invert')+'\n'+get(doc,'append_advance')+'\nmod old {use super::*;\n'+common+'\n'+original+'\n}\nmod next {use super::*;\n'+common+'\n'+candidate+'\n}\n'+tests;
const out=__dirname+'/🗑️generated/replace-linear-no-codegen';const result=cp.spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2024','--test','-Zno-codegen','-o',out,'-'],{input:code,encoding:'utf8'});process.stdout.write(result.stdout);process.stderr.write(result.stderr);if(result.status===0)console.log('exact live Rust functions and detached candidate typechecked, no codegen');process.exitCode=result.status??1;
