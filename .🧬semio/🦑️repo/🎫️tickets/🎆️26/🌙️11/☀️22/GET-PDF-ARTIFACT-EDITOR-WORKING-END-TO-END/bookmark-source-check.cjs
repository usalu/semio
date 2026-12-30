const { readFileSync } = require('node:fs');
const { spawnSync } = require('node:child_process');
const root = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page";
const file = root + '/🧭️navigation/🦀️.rs';
const original = readFileSync(file, 'utf8');
const parse = spawnSync('rustup', ['run','nightly-2026-07-20','rustc','--crate-name','bookmark_parse','--edition=2021','-Zparse-crate-root-only=yes',file], {encoding:'utf8'});
if (parse.status !== 0) throw Error(parse.stderr);
let source = original.slice(original.indexOf('pub fn destination_target('), original.indexOf('/// 🎬️ Where', original.indexOf('pub fn destination_target(')));
const horizontal = 'let y = upper.map_or(height / 2.0, down);\n            ([0.0, y, width, y], [false, upper.is_some()], true)';
const vertical = 'let x = left.map_or(width / 2.0, across);\n            ([x, 0.0, x, height], [left.is_some(), false], true)';
if (process.argv.includes('--candidate')) {
 if (source.split(horizontal).length !== 2 || source.split(vertical).length !== 2) throw Error('source anchors changed');
 source=source.replace(horizontal, 'if let Some(upper) = upper.filter(|_| snapshot.pages[index].rotate.rem_euclid(180) == 90) {\n                let x = place(media[0].min(media[2]), upper).0;\n                ([x, height / 2.0, x + width, height / 2.0], [true, false], true)\n            } else {\n                let y = upper.map_or(height / 2.0, down);\n                ([0.0, y, width, y], [false, upper.is_some()], true)\n            }');
 source=source.replace(vertical, 'if let Some(left) = left.filter(|_| snapshot.pages[index].rotate.rem_euclid(180) == 90) {\n                let y = place(left, media[1].max(media[3])).1;\n                ([width / 2.0, y, width / 2.0, y + height], [false, true], true)\n            } else {\n                let x = left.map_or(width / 2.0, across);\n                ([x, 0.0, x, height], [left.is_some(), false], true)\n            }');
}
if (!process.argv.includes('--candidate')) for (const required of ['([x, height / 2.0, x + width, height / 2.0], [true, false], true)', '([width / 2.0, y, width / 2.0, y + height], [false, true], true)']) if (!source.includes(required)) throw Error('missing mounted branch ' + required);
for (const untouched of ['PdfDestinationFit::FitBoundingBoxHorizontal { top: upper } => {', 'let y = upper.map_or((above + below) / 2.0, down);', 'PdfDestinationFit::FitBoundingBoxVertical { left } => {', 'let x = left.map_or((before + after) / 2.0, across);', 'let y = upper.map_or(height / 2.0, down);', 'let x = left.map_or(width / 2.0, across);']) if (!source.includes(untouched)) throw Error('lost unchanged branch ' + untouched);
const stubs = `#[derive(Clone)] struct PdfPage { media_box: [f64;4], rotate:i32 }
struct Named { name:String, destination:PdfDestination }
struct PdfSnapshot { pages:Vec<PdfPage>, named_destinations:Vec<Named> }
struct PageAnchor { bounds:[f64;4], pin:[bool;2], fits:bool }
enum FollowTarget { Page { page:usize, anchor:Option<PageAnchor>, zoom:Option<f64> } }
enum PdfDestination { Named {name:String}, Page {page:u32, fit:PdfDestinationFit} }
enum PdfDestinationFit { Xyz {left:Option<f64>,top:Option<f64>,zoom:Option<f64>}, Fit, FitHorizontal {top:Option<f64>}, FitVertical {left:Option<f64>}, FitRectangle {rect:[f64;4]}, FitBoundingBox, FitBoundingBoxHorizontal {top:Option<f64>}, FitBoundingBoxVertical {left:Option<f64>} }
struct Viewport; impl Viewport { fn clip_rect(&self)->[f64;4]{[0.,0.,1.,1.]} fn point(&self,x:f64,y:f64)->(f64,f64){(x,y)} fn rect(&self,x:f64,y:f64,w:f64,h:f64)->(f64,f64,f64,f64){(x,y,w,h)} }
struct Object {page:usize,x:f64,y:f64,width:f64,height:f64}
fn unplaced_viewport(_: &PdfPage)->Viewport{Viewport} fn visible_objects(_: &PdfSnapshot,_:&str)->Vec<Object>{vec![]}
`;
const compiled=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--crate-name','bookmark_fixture','--edition=2021','--test','-Zno-codegen','-'],{input:stubs+source,encoding:'utf8'});
if(compiled.status !== 0)throw Error(compiled.stderr);
console.log('Full source parses and extracted destination reducer type-checks');
