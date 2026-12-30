const a = require('node:assert/strict');
const f = require('node:fs');
const p = require('node:path');
const {spawnSync} = require('node:child_process');
const schema = JSON.parse(f.readFileSync(p.join(__dirname, 'thumbnail-page-label-cases.json'), 'utf8'));
const mounted = f.readFileSync(p.join(process.argv[2], '🔭️view', '🖼️thumbnails', '🦀️.rs'), 'utf8');
const indexed = mounted.includes('PdfPageLabels');
const nav = f.readFileSync(p.join(process.argv[2],'../../🧬️schema/📸️snapshot/📐️model/🎯️navigation/🦀️.rs'),'utf8');
const lens = nav.match(/^pub struct PdfPageLabels[\s\S]+?^impl[\s\S]+?^}/m)?.[0];
a.ok(lens);
const labelsOf = source => indexed ? '&PdfPageLabels::new('+source+')' : source;
const candidate = mounted.match(/^fn thumbnail_label_suffix[\s\S]+?(?=^fn numbers\()/m)?.[0];
const renderer = candidate || 'fn thumbnail_caption(_: &[PdfPageLabelRange], _:usize,_:Locale,physical:&str,tail:&str)->UiText{UiText::clipped_parts(&[physical,tail])}';
const textOwner = f.readFileSync('🧰️framework/🔨️modules/🖱️ui/🧬️contract/🔤️text/🦀️.rs','utf8');
const exactClipping = textOwner.match(/^    pub fn clipped_parts[\s\S]+?^    \}/m)?.[0];
a.ok(exactClipping);
const range = item => `PdfPageLabelRange{start_index:${item.index},style:${item.style ? 'Some(PdfPageLabelStyle::'+item.style+')':'None'},prefix:${item.prefix===null?'None':'Some('+JSON.stringify(item.prefix)+'.into())'},start:${item.start}}`;
const root = [`
#![allow(dead_code)]
mod semio_ui_contract { pub const UI_TEXT_MAX_BYTES:usize=512; }
use semio_ui_contract::UI_TEXT_MAX_BYTES;
const UI_TEXT_CLIP_MARK:&str="…";
struct UiText {bytes:[u8;UI_TEXT_MAX_BYTES],len:u16}
impl Default for UiText {fn default()->Self {Self{bytes:[0;UI_TEXT_MAX_BYTES],len:0}}}
impl UiText {fn as_str(&self)->&str{std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap()}
`, exactClipping, `
}
enum Locale{En,De}
fn label(locale:Locale,en:&str,de:&str)->String{match locale{Locale::En=>en.into(),Locale::De=>de.into()}}
fn page_number(i:usize)->usize{i+1}
enum PdfPageLabelStyle{Decimal,RomanUpper,RomanLower,LettersUpper,LettersLower}
struct PdfPageLabelRange{start_index:u32,style:Option<PdfPageLabelStyle>,prefix:Option<String>,start:u32}
fn round(ranges:&[PdfPageLabelRange],page:usize,locale:Locale, expected:&str){
    let caption=thumbnail_caption(${labelsOf('ranges')},page,locale,"Page row", "");
    assert_eq!(caption.as_str(),expected,"page {page}");
}
`, lens, renderer, 'fn main(){',
`let labels=[${schema.ranges.map(range).join(',')}];`,
...schema.expected.map((expected,page) => `round(&labels,${page},Locale::En,${JSON.stringify('Page row · Page label '+expected)});`),
`round(&labels, 7,Locale::De,"Page row · Seitenbezeichnung A-8");
round(&[], 3,Locale::En,"Page row");
round(&[PdfPageLabelRange{start_index:4,style:None,prefix:Some("Late".into()),start:1}], 0,Locale::En,"Page row");
round(&[PdfPageLabelRange{start_index:0,style:Some(PdfPageLabelStyle::Decimal),prefix:None,start:1}], 3,Locale::En,"Page row");
round(&[PdfPageLabelRange{start_index:0,style:Some(PdfPageLabelStyle::RomanUpper),prefix:None,start:1994}], 0,Locale::En,"Page row · Page label MCMXCIV");
let large=[PdfPageLabelRange{start_index:0,style:Some(PdfPageLabelStyle::LettersLower),prefix:None,start:u32::MAX}];
let long=thumbnail_caption(${labelsOf('&large')},0,Locale::En,"Page row selected"," - here: visitor");
assert!(long.as_str().starts_with("Page row selected · Page label "));
assert!(long.as_str().ends_with("…"));
assert!(long.as_str().len()<=512);
let unicode=[PdfPageLabelRange{start_index:0,style:None,prefix:Some("付".repeat(513)),start:1}];
let long=thumbnail_caption(${labelsOf('&unicode')},0,Locale::En,"Page row","");
assert!(long.as_str().starts_with("Page row · Page label 付"));
assert!(long.as_str().ends_with("…") && long.as_str().len()<=512);
let ordered=[PdfPageLabelRange{start_index:4,style:None,prefix:Some("Winner".into()),start:1},
    PdfPageLabelRange{start_index:0,style:None,prefix:Some("Earlier".into()),start:1}];
round(&ordered,4,Locale::En,"Page row · Page label Winner");
let mut massive:Vec<_>=(0..60_000).map(|index|PdfPageLabelRange{start_index:index,style:None,prefix:Some(index.to_string()),start:1}).collect();
massive.insert(4_001,PdfPageLabelRange{start_index:4_000,style:None,prefix:Some("same index prefers last definition".into()),start:1});
round(&massive,4_000,Locale::En,"Page row · Page label same index prefers last definition");
let before=std::time::Instant::now();let labels=${labelsOf('massive.as_slice()')};
for i in 0..1024 {let page=(i*41_333)%60_000;let text=thumbnail_caption(labels,page,Locale::En,"Page row", "");
    assert!(text.as_str().ends_with(&page.to_string()),"logical page {page}");std::hint::black_box(text);}
println!("1024 caption queries with 60001 ranges: {:?}",before.elapsed());
}`].join('\n');
const generated = p.join(__dirname, '🗑️generated');
const rs = p.join(generated,'thumbnail-page-label-check.rs');
const exe = p.join(generated,process.platform==='win32'?'thumbnail-page-label-check.exe':'thumbnail-page-label-check');
f.writeFileSync(rs,root);
a.equal(spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1',rs,'-o',exe],{stdio:'inherit'}).status,0);
a.equal(spawnSync(exe,[],{stdio:'inherit'}).status,0);
console.log('20 independent fixture labels, bilingual captions, and extent controls passed exact Rust');
