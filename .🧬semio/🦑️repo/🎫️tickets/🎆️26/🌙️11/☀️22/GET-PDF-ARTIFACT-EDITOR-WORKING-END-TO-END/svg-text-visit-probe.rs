use std::marker::PhantomData;
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum Fault{Limit,Allocation}
enum PdfFault{SvgExportLimit}
fn refuse(_:PdfFault,_:&str)->Fault{Fault::Limit}
fn fault(_:&str)->Fault{Fault::Allocation}

trait PdfProgram{}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum ObjectKind{Text,Form,Other}
#[derive(Clone)]
struct PageObject{text:String,kind:ObjectKind,hidden:bool,ctm:[f64;6],quad:[(f64,f64);4]}
#[derive(Clone)]
struct Program(Vec<PageObject>);
impl PdfProgram for Program{}
struct PdfPage{content:Program}
struct Form{name:String,content:Program}
struct PdfSnapshot{pages:Vec<PdfPage>,forms:Vec<Form>}
impl PdfSnapshot{
 fn form(&self,name:&str)->Option<&Form>{self.forms.iter().find(|f| f.name==name)}
}
struct Layers;
impl Layers{
 fn new(_:&PdfSnapshot,_:&str)->Self{Self}
 fn hidden_operators(&self,_:&dyn PdfProgram){}
 fn hides(&self,_:&PdfSnapshot,_:&PdfPage,object:&PageObject,_:&())->bool{object.hidden}
}
struct FontMeasurements<'a>(PhantomData<&'a PdfSnapshot>);
impl<'a> FontMeasurements<'a>{fn new(_:&'a PdfSnapshot)->Self{Self(PhantomData)}}
#[derive(Clone,Copy)]
struct PageViewport;
impl PageViewport{fn point(self,x:f64,y:f64)->(f64,f64){(x+2.0,y-3.0)}}
static FORMS:AtomicUsize=AtomicUsize::new(0);
fn page_objects(_:&PdfSnapshot,_:usize,p:&PdfPage,_:&mut FontMeasurements<'_>)->Vec<PageObject>{p.content.0.clone()}
fn form_objects(_:&PdfSnapshot,f:&Form,_:&PageObject,_:[f64;6],_:&mut FontMeasurements<'_>)->Vec<PageObject>{FORMS.fetch_add(1,Relaxed);f.content.0.clone()}
fn text(text:&str,hidden:bool)->PageObject{object(text,ObjectKind::Text,hidden)}
fn form(text:&str,hidden:bool)->PageObject{object(text,ObjectKind::Form,hidden)}
fn object(text:&str,kind:ObjectKind,hidden:bool)->PageObject{
 PageObject{text:text.to_owned(),kind,hidden,ctm:[1.,0.,0.,1.,0.,0.],quad:[(0.,2.),(7.,2.),(7.,5.),(0.,5.)]}
}
fn main(){
 let doc=PdfSnapshot{
  pages:vec![PdfPage{content:Program(vec![text("CAFÉ & <A>",false),text("hidden text",true),form("first",false),text(" ",false),form("hidden",true),object("ignored",ObjectKind::Other,false),text("last",false)])}],
  forms:vec![
   Form{name:"first".into(),content:Program(vec![text("form Ω",false),form("nested",false),text("hidden nested",true)])},
   Form{name:"nested".into(),content:Program(vec![text("nested",false)])},
   Form{name:"hidden".into(),content:Program(vec![text("never visible",false)])},
  ],
 };
 let expected=old::text_overlay(&doc,0,PageViewport,usize::MAX).unwrap();
 let actual=text_overlay(&doc,0,PageViewport,expected.len()).unwrap();
 assert_eq!(expected,actual);
 assert_eq!(text_overlay(&doc,1,PageViewport,0),Ok(String::new()));
 let plain=page_texts(&doc,0,&doc.pages[0],&mut FontMeasurements::new(&doc),None);
 assert_eq!(plain.iter().map(|o|o.text.as_str()).collect::<Vec<_>>(),["CAFÉ & <A>","hidden text","form Ω","nested","hidden nested"," ","never visible","last"]);
 FORMS.store(0,Relaxed);
 assert_eq!(old::text_overlay(&doc,0,PageViewport,40),Err(Fault::Limit));
 let old_visits=FORMS.load(Relaxed);
 FORMS.store(0,Relaxed);
 assert_eq!(text_overlay(&doc,0,PageViewport,40),Err(Fault::Limit));
 let new_visits=FORMS.load(Relaxed);
 assert_eq!((old_visits,new_visits),(2,0));
 println!("Nested form placements before SVG limit refusal: {old_visits} -> {new_visits}");
 println!("<svg>{actual}</svg>");
}
