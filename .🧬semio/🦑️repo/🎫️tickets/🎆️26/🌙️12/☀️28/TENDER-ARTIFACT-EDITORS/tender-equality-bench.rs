//! 🧪️ Compares actual equality-cursor source with derived equality on minimal equivalent structs.
#[derive(Clone,PartialEq)] struct Item { id:String,code:String,title:String,description:String,unit:String,quantity:f64,price:f64,tax:Option<f64>,provisional:Option<u8>,group:Option<String>,variant:Option<u8>,kind:u8 }
#[derive(Clone,PartialEq)] struct Tender { title:String,number:String,client:String,currency:String,date:String,tax:f64,items:Vec<Item>,commercial:Vec<String>,unpriced:bool }
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/tender_equality.rs"] mod tender_equality;
fn main(){
 let row=Item{id:"i".repeat(12),code:"code".into(),title:"title".repeat(4),description:"detail".repeat(32),unit:"m".into(),quantity:2.,price:3.,tax:None,provisional:None,group:None,variant:None,kind:0}; let a=Tender{title:"document".into(),number:String::new(),client:String::new(),currency:String::new(),date:String::new(),tax:1.,items:vec![row;100],commercial:vec![],unpriced:false};let b=a.clone();let reps=1000;
 let start=std::time::Instant::now();for _ in 0..reps {std::hint::black_box(std::hint::black_box(&a)==std::hint::black_box(&b));}let direct=start.elapsed();
 let start=std::time::Instant::now();for _ in 0..reps {let mut cursor=tender_equality::TenderEqualityCursor::new(std::hint::black_box(&a),std::hint::black_box(&b));loop{if let Some(value)=cursor.advance(&a,&b,4096).result.unwrap(){std::hint::black_box(value);break}}}let staged=start.elapsed();
 println!("derived={direct:?} cursor={staged:?} ratio={:.1}",staged.as_secs_f64()/direct.as_secs_f64());
}
