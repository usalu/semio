/** 🧪️ Extracts the production borrowed-text cursor into a tiny standalone Rust verification harness. */
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../../..");
const paged = join(root, "🧰️framework/🔨️modules/🌱️value/📝️text/📦️paged/🦀️.rs");
const trait = join(root, "🧰️framework/🔨️modules/🌱️value/📦️paged/📖️read/🔤️.rs");
const source = readFileSync(paged, "utf8");
const between = (start: string, end: string) => {
  const first = source.indexOf(start), last = source.indexOf(end, first);
  if (first < 0 || last < 0) throw Error(`Missing production boundary ${start}`);
  return source.slice(first, last);
};
const cursor = between("#[derive(Clone,Copy)]\npub struct TextReadView", "    /// 🎟️ Copies one caller window");
const view = between("impl<'a> TextReadView<'a>{", "    /// 🔤️ Advances one validated Unicode scalar");
const code = `extern crate self as semio_framework_value_control_contract;
#[path = ${JSON.stringify(trait)}] mod contract;
pub use contract::Utf8Text;
use std::task::Poll;
#[derive(Debug)] pub struct ValueError;
impl ValueError { fn invariant(_: &str) -> Self { Self } }
trait TextReadSource { fn byte_len(&self) -> usize; fn byte_at(&self, index: usize) -> Option<u8>; }
struct PagedList<T, const N: usize>(Vec<T>);
impl<T, const N: usize> PagedList<T, N> { fn get(&self, index: usize) -> Option<&T> { self.0.get(index) } }
${cursor}}
${view}}
struct Chunks(Vec<String>);
impl Utf8Text for Chunks {
 fn text_bytes(&self)->usize { self.0.iter().map(String::len).sum() }
 fn text_chunk_count(&self)->usize { self.0.len() }
 fn text_chunk(&self,index:usize)->Option<&str> { self.0.get(index).map(String::as_str) }
}
fn main() {
 let source=Chunks(vec![String::new(),"é".into(),"雪".into(),"EPW".into()]);
 let view=TextReadView::from_native(&source);
 assert_eq!(view.len(),8);
 let mut cursor=TextReadCursor::default();
 let mut output=[0u8;8];
 let expected=[Poll::Pending,Poll::Ready(2),Poll::Pending,Poll::Ready(3),Poll::Pending,Poll::Ready(3)];
 let offsets=[0,0,2,2,5,5];
 for (wanted,offset) in expected.into_iter().zip(offsets) {
   let step=cursor.copy_step(view,offset,&mut output[offset..]).unwrap();
   assert_eq!(step,wanted);
 }
 assert_eq!(&output,"é雪EPW".as_bytes());
 println!("native UTF-8 chunks passed");
}
`;
const folder = resolve(import.meta.dirname, "../🗑️generated/native-text-harness");
mkdirSync(folder, {recursive: true});
writeFileSync(join(folder, "main.rs"), code);
console.log(join(folder, "main.rs"));
