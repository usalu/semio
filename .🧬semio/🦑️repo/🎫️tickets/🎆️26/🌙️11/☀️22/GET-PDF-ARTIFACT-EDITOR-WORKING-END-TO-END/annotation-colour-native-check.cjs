const fs=require("fs"),{spawnSync}=require("child_process"),base=process.argv[2];const read=name=>fs.readFileSync(base+"/"+name,"utf8");const section=(source,start,end)=>{const a=source.indexOf(start),b=source.indexOf(end,a+start.length);if(a<0||b<0) throw Error(start);return source.slice(a,b)}; const colours=read("🧮️function-colour/🦀️.rs");const inspector=read("🔎️inspector/🦀️.rs");const painter=read("🗺️scene/🖍️annotation-default/🦀️.rs");
if(!inspector.includes("fields.extend(annotation_color_fields(snapshot, &annotation));")||!painter.includes("function_colour::annotation_colour_rgb(snapshot, values)")||!read("🗺️scene/📦️packages/🦀️rust/🦀️.rs").includes("pub use self::function_colour::*;")||!read("🗂️panels/📦️packages/🦀️rust/🦀️.rs").includes("use semio_s_artifact_stdio_pdf_page_editor_paint::*;"))throw Error("mounted shared owner mismatch");
const prelude=`
#![allow(dead_code)]
pub struct PdfSnapshot;
pub enum PdfColorSpace { DeviceGray, DeviceRgb, DeviceCmyk }
fn rgb(_: &PdfSnapshot, space: &PdfColorSpace, components: &[f64]) -> Option<[f64;3]> {
    let unit = |index: usize| components.get(index).map(|value| value.clamp(0.0, 1.0));
    Some(match space {
        PdfColorSpace::DeviceGray => [unit(0)?; 3],
        PdfColorSpace::DeviceRgb => [unit(0)?, unit(1)?, unit(2)?],
        PdfColorSpace::DeviceCmyk => cmyk(unit(0)?, unit(1)?, unit(2)?, unit(3)?),
    })
}
struct PdfAnnotation { color: Vec<f64> }
mod ui { pub enum InputKind { Number } }
struct InspectorField {
    id: &'static str, label_en: &'static str, label_de: &'static str,
    action: &'static str, key: &'static str, kind: ui::InputKind, value: String,
    numbers: Vec<(&'static str, f64)>, text: Option<String>, object_key: Option<String>,
}
fn shown_number(value: f64) -> String { value.to_string() }
`;
const fixture=JSON.parse(read("🧪️tests/🔬️unit/✍️authoring/🧪️authoring.json"));
const rustArray=array=>JSON.stringify(array.map(value=>String(value).includes(".")?String(value):value+".0")).replaceAll('"',"");
const cases=fixture.annotationInspectorColours.flatMap(({input,displayed,edited},i)=>[`#[test] fn sample_${i}() { const DISPLAYED:[f64;3]=${rustArray(displayed)}; const EDITED:[f64;3]=${rustArray(edited)}; let fields=annotation_color_fields(&PdfSnapshot,&PdfAnnotation{color:vec!${rustArray(input)}}); let result:Vec<f64>=fields[1].numbers.iter().map(|(key,value)|if *key=="green"{EDITED[1]}else{*value}).collect(); assert_eq!(fields[1].numbers.iter().map(|(_,value)|*value).collect::<Vec<_>>(),DISPLAYED); assert_eq!(result,EDITED); }`]);
const edition=["run","nightly-2026-07-20","rustc","--crate-name","fixture","--edition=2021"];
const fixtureSource=[prelude,section(colours,"pub fn annotation_colour_rgb(","/// 🖼️ Converts image sample components"),section(colours,"fn cmyk(c:","fn srgb_encode("),section(inspector,"fn annotation_color_fields(","fn annotation_box("),...cases].join("\n");
function check(args,input){const result=spawnSync("rustup",[...edition,...args],{input,encoding:"utf8"});if(result.error)throw result.error;if(result.status!==0)throw Error(result.stderr);}
check(["--test","-Zno-codegen","-"],fixtureSource);
for(const part of ["🧮️function-colour/🦀️.rs","🗺️scene/🖍️annotation-default/🦀️.rs","🔎️inspector/🦀️.rs","🧪️tests/🔬️unit/✍️authoring/🦀️.rs"])
  check(["-Zparse-crate-root-only=yes",base+"/"+part]);
console.log("Pinned Rust type-checked extracted annotation converter, inspector and four vectors; parsed four complete source files.");
