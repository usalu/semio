import pathlib,subprocess,sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio');base=root/'✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface';p=base/'🗂️design-case-surface/✏️case-edits/🦀️.rs';s=p.read_text();body=s[s.index('pub fn case_add_action<'):s.index('\n/// 📚️ The case browser panel',s.index('pub fn case_add_action<'))];assert 'pub use case_edits::*;' in (base/'🗂️design-case-surface/🦀️.rs').read_text();assert 'pub use design_case_surface::*;' in (base/'🧾️panels/🦀️.rs').read_text()
out=pathlib.Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);rust=out/'catalogue-case-add-export.rs';binary=out/'catalogue-case-add-export.exe'
shim=r'''
trait CaseCatalogue{}struct C;impl CaseCatalogue for C{}struct CaseRow;struct Locale;type BuiltNode=String;type UiAssemblyResult<T>=Result<T,String>;
fn ui_error(v:&str)->String{v.into()}fn insert_case_edit<T:CaseCatalogue>(_:&[CaseRow],_:&str,_:usize)->Result<(),()>{Ok(())}fn norm_ui_label(s:String)->Result<String,String>{Ok(s)}fn chrome(a:&str,_:&str,_:Locale)->String{a.into()}fn edit_action(_:&'static str,_:&())->Result<(),String>{Ok(())}fn tree_item_with_action(id:String,_:String,_:Option<String>,_:())->UiAssemblyResult<BuiltNode>{Ok(id)}
mod design_case_surface{use super::*;mod case_edits{use super::*;
'''
tail=r'''
} pub use case_edits::*;}use design_case_surface::*;
mod catalogue{use super::*;pub fn call()->UiAssemblyResult<BuiltNode>{super::case_add_action::<C>(&[],"beam","row",Locale,"controller")}}
fn main(){assert_eq!(catalogue::call().unwrap(),"norm-catalogue.case-add.row");println!("Production case-add action resolves through both actual panel re-export layers.");}
'''
rust.write_text(shim+body+tail);compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021',str(rust),'-o',str(binary)],cwd=root,check=True);subprocess.run([str(binary)],cwd=root,check=True)
