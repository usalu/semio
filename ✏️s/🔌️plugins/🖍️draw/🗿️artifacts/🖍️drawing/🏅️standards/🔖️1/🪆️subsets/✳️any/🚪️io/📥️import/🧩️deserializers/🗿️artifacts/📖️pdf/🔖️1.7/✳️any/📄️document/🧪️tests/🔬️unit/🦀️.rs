//! 🧪️ Page programs and byte fixtures shared with the TypeScript twin; expected layers are derived by hand from ISO 32000-1.
use serde_json::{json,Map,Value};
use super::program::PdfPageProgram;
use super::{PdfImportJob,PdfImportLimits};
use super::stdio::read_pdf_page_program;
use super::insert::{insertion_parent,plan_pdf_insert,PdfPlacement};
use super::batch::{PdfBatch,PdfBatchLimits,PdfBatchPlacement,PDF_BATCH_FILES};
use semio_ui_locale::{LocalizedLabel,Locale,Terminology};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

fn placed(images:Vec<Value>)->PdfPageProgram {
    let operators=(0..images.len()).map(|at|json!({"op":"Do","args":[format!("Im{at}")]})).collect::<Vec<_>>();
    let images=images.into_iter().enumerate().map(|(at,image)|(format!("Im{at}"),image)).collect::<Map<_,_>>();
    serde_json::from_value(json!({"mediaBox":[0,0,100,100],"operators":operators,"resources":{"images":images}})).unwrap()
}
/// ⏱️ A page of twenty photographs is admitted a bounded turn at a time: every picture takes its own few steps and no step takes two.
#[test]
fn a_page_of_many_pictures_is_admitted_a_bounded_turn_at_a_time() {
    let (count,side)=(20_usize,128_usize);
    let images=(0..count).map(|at|json!({"width":side,"height":side,"bits":8,"colorSpace":{"family":"rgb"},"data":(0..side*side*3).map(|byte|((byte*7+at*13)%251) as u8).collect::<Vec<_>>()})).collect();
    let mut job=PdfImportJob::new(placed(images),"import",PdfImportLimits::default()).unwrap();
    let (mut steps,mut completed)=(0,0);
    loop {
        let progress=job.advance(64).unwrap();
        steps+=1;
        assert!(progress.completed>=completed);
        completed=progress.completed;
        if progress.done {break;}
    }
    assert!((count*4..=count*9).contains(&steps),"{steps} steps");
    assert_eq!(job.take().unwrap().0.assets.len(),count);
}
#[test]
fn a_page_import_cancels_between_the_turns_of_one_picture() {
    let data=vec![7_u8;512*512*3];
    let mut job=PdfImportJob::new(placed(vec![json!({"width":512,"height":512,"bits":8,"colorSpace":{"family":"rgb"},"data":data})]),"import",PdfImportLimits::default()).unwrap();
    for _ in 0..3 {assert!(!job.advance(1).unwrap().done);}
    job.cancel();
    assert!(job.advance(1).is_err()&&job.take().is_err());
}
/// 📷️ An embedded JPEG that the page draws unchanged is kept as it is; one whose own turn the page ignores is converted.
#[test]
fn an_embedded_jpeg_is_taken_over_without_encoding() {
    let pictures:Value=serde_json::from_str(include_str!("../../../../../../../../../../🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️.json")).unwrap();
    let file=|name:&str|base64_codec::base64_standard_decode(pictures["pictures"].as_array().unwrap().iter().find(|row|row["name"]==name).unwrap()["data"].as_str().unwrap().as_bytes()).unwrap();
    for (name,size,media) in [("jpeg-progressive",[24,16],"image/jpeg"),("jpeg-orientation-6",[16,8],"image/png")] {
        let source=file(name);
        let (document,_)=run(placed(vec![json!({"width":size[0],"height":size[1],"bits":8,"encoding":"jpeg","data":source})]),PdfImportLimits::default(),1).unwrap();
        let asset=document.assets.values().next().unwrap();
        assert_eq!((asset.width,asset.height,asset.media_type.to_string_owner()),(size[0],size[1],media.to_owned()),"{name}");
        if media=="image/jpeg" {assert_eq!(asset.bytes(),semio_framework_pixels::remove_image_metadata(&source),"{name}");}
    }
}
fn fixture()->Value {serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()}
fn rounded(value:f64)->String {
    let out=(value*1000.0).round()/1000.0;
    if out==0.0 {"0".into()} else {out.to_string()}
}
fn number(value:&Value)->String {rounded(value.as_f64().unwrap())}
fn list(values:&[&Value])->String {values.iter().map(|value|number(value)).collect::<Vec<_>>().join(" ")}
fn colour(value:&Value)->String {value.as_array().unwrap().iter().map(number).collect::<Vec<_>>().join(" ")}
fn paint(fill:&Value)->String {
    let stops=||fill["stops"].as_array().unwrap().iter().map(|stop|format!("{} {}",number(&stop["offset"]),colour(&stop["color"]))).collect::<Vec<_>>().join("; ");
    match fill["kind"].as_str().unwrap() {
        "solid"=>format!("solid {}",colour(&fill["color"])),
        "linearGradient"=>format!("linear {} | {}",list(&[&fill["x1"],&fill["y1"],&fill["x2"],&fill["y2"]]),stops()),
        "radialGradient"=>format!("radial {} | {}",list(&[&fill["cx"],&fill["cy"],&fill["r"]]),stops()),
        other=>other.into(),
    }
}
fn stroke(line:&Value)->String {
    let mut out=format!("{} w{} {} {}",line["paint"].as_object().map_or_else(||format!("solid {}",colour(&line["color"])),|_|paint(&line["paint"])),number(&line["width"]),line["cap"].as_str().unwrap(),line["join"].as_str().unwrap());
    if let Some(limit)=line["miterLimit"].as_f64() {out.push_str(&format!(" m{}",rounded(limit)));}
    if let Some(dash)=line["dash"].as_array() {out.push_str(&format!(" dash {}",dash.iter().map(number).collect::<Vec<_>>().join(" ")));}
    if let Some(offset)=line["dashOffset"].as_f64() {out.push_str(&format!(" offset {}",rounded(offset)));}
    out
}
fn matrix(transform:&Value)->String {
    let get=|key:&str|transform[key].as_f64().unwrap();
    let (sine,cosine)=get("rotation").sin_cos();
    let (shear,sy)=(get("shear"),get("scaleY"));
    [cosine*get("scaleX"),sine*get("scaleX"),cosine*shear-sine*sy,sine*shear+cosine*sy,get("x"),get("y")].into_iter().map(rounded).collect::<Vec<_>>().join(" ")
}
fn path(segments:&Value)->String {
    let point=|value:&Value|format!("{} {}",number(&value[0]),number(&value[1]));
    segments.as_array().unwrap().iter().map(|segment|match segment["kind"].as_str().unwrap() {
        "move"=>format!("M{}",point(&segment["to"])),
        "line"=>format!("L{}",point(&segment["to"])),
        "quad"=>format!("Q{} {}",point(&segment["ctrl"]),point(&segment["to"])),
        "cubic"=>format!("C{} {} {}",point(&segment["ctrl1"]),point(&segment["ctrl2"]),point(&segment["to"])),
        _=>"Z".into(),
    }).collect::<Vec<_>>().join(" ")
}
fn outline(layer:&Value)->Value {
    let mut out=Map::new();
    for key in ["kind","id","name"] {out.insert(key.into(),layer[key].clone());}
    let kind=layer["kind"].as_str().unwrap();
    if layer["visible"]==false {out.insert("visible".into(),false.into());}
    if layer["opacity"].as_f64()!=Some(1.0) {out.insert("opacity".into(),layer["opacity"].clone());}
    if layer["blendMode"]!="normal" {out.insert("blend".into(),layer["blendMode"].clone());}
    let placed=matrix(&layer["transform"]);
    if placed!="1 0 0 1 0 0" {out.insert("matrix".into(),placed.into());}
    let attributes=&layer["attributes"];
    if !attributes["fill"].is_null() {out.insert("fill".into(),paint(&attributes["fill"]).into());}
    if !attributes["stroke"].is_null() {out.insert("stroke".into(),stroke(&attributes["stroke"]).into());}
    if kind=="path" {
        out.insert("path".into(),path(&layer["segments"]).into());
        if attributes["fillRule"]=="evenodd" {out.insert("rule".into(),"evenodd".into());}
    }
    if !attributes["compositing"]["mask"].is_null() {out.insert("mask".into(),attributes["compositing"]["mask"]["mode"].clone());}
    if kind=="image" {out.insert("image".into(),format!("{} {} {}",layer["imageKey"].as_str().unwrap(),number(&layer["width"]),number(&layer["height"])).into());}
    if kind=="text" {out.insert("text".into(),format!("{} {} {} {} {}",layer["content"].as_str().unwrap(),number(&layer["x"]),number(&layer["y"]),number(&layer["size"]),layer["fontFamily"].as_str().unwrap()).into());}
    if kind=="group" {out.insert("children".into(),layer["children"].as_array().unwrap().iter().map(outline).collect::<Vec<_>>().into());}
    Value::Object(out)
}
fn run(program:PdfPageProgram,limits:PdfImportLimits,budget:usize)->Result<(DrawingSnapshot,Value),String> {
    let mut job=PdfImportJob::new(program,"import",limits).map_err(|refusal|refusal.code().to_owned())?;
    while !job.advance(budget).map_err(|refusal|refusal.code().to_owned())?.done {}
    let (document,report)=job.take().map_err(|refusal|refusal.code().to_owned())?;
    let dropped=report.dropped.iter().map(|(kind,count)|(kind.key().to_owned(),Value::from(*count))).collect::<Map<_,_>>();
    Ok((document,Value::Object(dropped)))
}
fn outlines(document:&DrawingSnapshot)->Vec<Value> {serde_json::to_value(document).unwrap()["layers"].as_array().unwrap().iter().map(outline).collect()}

#[test]
fn page_programs_become_the_expected_layers() {
    for case in fixture()["cases"].as_array().unwrap() {
        let program:PdfPageProgram=serde_json::from_value(case["program"].clone()).unwrap();
        for budget in [1,64] {
            let (document,dropped)=run(program.clone(),Default::default(),budget).unwrap();
            assert_eq!(Value::from(outlines(&document)),case["layers"],"{}",case["name"]);
            assert_eq!(dropped,case.get("dropped").cloned().unwrap_or_else(||json!({})),"{}",case["name"]);
            let written=serde_json::to_value(&document).unwrap();
            assert_eq!(written.get("assets").cloned().unwrap_or_else(||json!({})),case.get("assets").cloned().unwrap_or_else(||json!({})),"{}",case["name"]);
            if let Some(artboard)=case.get("artboard") {assert_eq!(&json!([written["artboard"]["width"].as_f64().unwrap() as u32,written["artboard"]["height"].as_f64().unwrap() as u32]),artboard,"{}",case["name"]);}
        }
    }
}

#[test]
fn refused_pages_leave_no_drawing() {
    for case in fixture()["refusals"].as_array().unwrap() {
        let program:PdfPageProgram=serde_json::from_value(case["program"].clone()).unwrap();
        let mut limits=PdfImportLimits::default();
        if let Some(layers)=case["layerLimit"].as_u64() {limits.layers=layers as usize;}
        assert_eq!(run(program,limits,64).err().as_deref(),case["refusal"].as_str(),"{}",case["name"]);
    }
}

#[test]
fn pdf_bytes_read_through_stdio_become_the_expected_layers() {
    let shapes=include_bytes!("../🧫️fixtures/📄️shapes.pdf").as_slice();
    let layers=include_bytes!("../🧫️fixtures/📄️layers.pdf").as_slice();
    for row in fixture()["files"].as_array().unwrap() {
        let bytes=if row["file"]=="📄️shapes.pdf" {shapes} else {layers};
        let page=row["page"].as_u64().unwrap() as usize;
        let program=read_pdf_page_program(bytes,Some(page),||Ok(())).unwrap();
        assert_eq!(program.pages as u64,row["pages"].as_u64().unwrap());
        let (document,dropped)=run(program,Default::default(),64).unwrap();
        assert_eq!(dropped,json!({}),"{} {page}",row["file"]);
        let mut actual=outlines(&document);
        if let Some(bounds)=row.get("textBounds") {
            let written=serde_json::to_value(&document).unwrap();
            for segment in written["layers"][1]["segments"].as_array().unwrap() {
                if let Some(to)=segment["to"].as_array() {
                    let (x,y)=(to[0].as_f64().unwrap(),to[1].as_f64().unwrap());
                    assert!(x>=bounds[0].as_f64().unwrap() && x<=bounds[2].as_f64().unwrap() && y>=bounds[1].as_f64().unwrap() && y<=bounds[3].as_f64().unwrap(),"glyph point {x} {y}");
                }
            }
            actual[1]["path"]="*".into();
        }
        assert_eq!(Value::from(actual),row["layers"],"{} {page}",row["file"]);
    }
    assert_eq!(read_pdf_page_program(layers,Some(3),||Ok(())).err().map(|refusal|refusal.code()),Some("drawing.import.pdf-page-out-of-range"));
    assert_eq!(read_pdf_page_program(b"not a pdf",None,||Ok(())).err().map(|refusal|refusal.code()),Some("drawing.import.pdf-unreadable"));
}

#[test]
fn cancelled_imports_stay_cancelled() {
    let program:PdfPageProgram=serde_json::from_value(fixture()["cases"][0]["program"].clone()).unwrap();
    let mut job=PdfImportJob::new(program,"import",Default::default()).unwrap();
    let progress=job.advance(3).unwrap();
    assert!(!progress.done && progress.completed==3 && progress.pending>0);
    job.cancel();
    assert!(job.advance(1).is_err() && job.take().is_err());
}

/// 🗣️ A label as the fixture writes it.
fn spoken(label:Option<&LocalizedLabel>)->Value {
    label.map_or(Value::Null,|label|json!({"en":label.resolve(Terminology::Native,Locale::En),"de":label.resolve(Terminology::Native,Locale::De)}))
}
#[test]
fn notices_count_each_left_out_kind_in_both_languages() {
    use super::report::{pdf_import_notice,PdfDroppedKind,PdfImportReport};
    let kinds=[("annotation",PdfDroppedKind::Annotation),("soft-mask",PdfDroppedKind::SoftMask)];
    for row in fixture()["notices"].as_array().unwrap() {
        let report=&row["report"];
        let dropped=kinds.iter().filter_map(|(key,kind)|report["dropped"][*key].as_u64().map(|count|(*kind,count as usize))).collect();
        let report=PdfImportReport {pages:report["pages"].as_u64().unwrap() as usize,page:report["page"].as_u64().unwrap() as usize,dropped};
        assert_eq!(spoken(pdf_import_notice(&report).as_ref()),row["notice"]);
    }
}

#[test]
fn inserted_pages_become_one_clipped_group() {
    for row in fixture()["inserts"].as_array().unwrap() {
        let program:PdfPageProgram=serde_json::from_value(row["program"].clone()).unwrap();
        let mut job=PdfImportJob::rooted(program,"import","pdf",Default::default()).unwrap();
        while !job.advance(64).unwrap().done {}
        let at=&row["placement"];
        let placement=PdfPlacement {parent:at["parent"].as_str().map(str::to_owned),index:at["index"].as_u64().map(|index|index as usize),centre:at["centre"].as_array().map(|centre|[centre[0].as_f64().unwrap(),centre[1].as_f64().unwrap()]),step:at["step"].as_u64().unwrap_or(0) as usize};
        let plan=plan_pdf_insert(job.take().unwrap().0,"pdf",&placement,row["chunk"].as_u64().unwrap() as usize);
        let layers=plan.layers.iter().map(|(parent,index,layer)|{
            let mut entry=Map::new();
            if let Some(parent)=parent {entry.insert("parent".into(),parent.clone().into());}
            if let Some(index)=index {entry.insert("index".into(),(*index).into());}
            entry.insert("layer".into(),outline(&serde_json::to_value(layer).unwrap()));
            Value::Object(entry)
        }).collect::<Vec<_>>();
        assert_eq!(Value::from(layers),row["layers"],"{}",row["name"]);
        assert_eq!(plan.selected,"pdf");
    }
}

#[test]
fn inserts_go_into_the_named_or_the_one_selected_open_group() {
    let parents=&fixture()["parents"];
    let layers=parents["layers"].as_array().unwrap().iter().map(complete).collect::<Vec<_>>();
    let document:DrawingSnapshot=serde_json::from_value(json!({"schema":"drawing.document","id":"d","layers":layers,"artboard":null})).unwrap();
    for row in parents["rows"].as_array().unwrap() {
        let selected=row["selected"].as_array().unwrap().iter().map(|id|id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        assert_eq!(insertion_parent(&document,row["named"].as_str(),&selected).as_deref(),row["parent"].as_str(),"{row}");
    }
}
/// 🧩️ The fixture's short group rows with the fields the strict layer codec asks for.
fn complete(group:&Value)->Value {
    let mut out=group.clone();
    out["opacity"]=json!(1.0);
    out["blendMode"]=json!("normal");
    out["transform"]=json!({"x":0.0,"y":0.0,"scaleX":1.0,"scaleY":1.0,"rotation":0.0,"shear":0.0});
    if out["attributes"].get("fillRule").is_none() {out["attributes"]["fillRule"]=json!("nonzero");}
    out["children"]=group["children"].as_array().unwrap().iter().map(complete).collect::<Vec<_>>().into();
    out
}

fn drop_files(row:&Value)->PdfBatch {
    let files=row["files"].as_array().unwrap();
    let names=files.iter().map(|file|file["name"].as_str().map(str::to_owned)).collect();
    let mut limits=PdfBatchLimits::default();
    if let Some(layers)=row["layerLimit"].as_u64() {limits.page.layers=layers as usize;}
    if let Some(bytes)=row["byteLimit"].as_u64() {limits.bytes=bytes as usize;}
    let placement=PdfBatchPlacement {document:"import".into(),root:"pdf".into(),parent:None,index:Some(3),centre:Some([500.0,400.0])};
    let mut batch=PdfBatch::new(names,row["pages"].as_str().map(str::to_owned),placement,limits,1024).unwrap();
    while !batch.done() {
        let Some(at)=batch.awaiting() else {
            let file=&row["files"][batch.current()];
            match batch.page_awaiting() {
                Some(page)=>{
                    let mut program=file["program"].clone();
                    program["pages"]=file["count"].clone();
                    program["page"]=page.into();
                    if file["broken"].as_array().is_some_and(|broken|broken.iter().any(|at|at.as_u64()==Some(page as u64))) {program["mediaBox"]=serde_json::json!([0,0,0,100]);}
                    batch.supply(serde_json::from_value(program).unwrap());
                }
                None=>batch.advance(1).unwrap(),
            }
            continue;
        };
        let file=&files[at];
        if !batch.admit_bytes(file["bytes"].as_u64().unwrap_or(1) as usize,16_777_216) {continue;}
        match (file["refusal"].as_str(),file["count"].as_u64()) {(Some(code),_)=>batch.fail(code),(None,Some(count))=>batch.choose(count as usize),(None,None)=>batch.supply(serde_json::from_value(file["program"].clone()).unwrap())}
        if row["cancelIn"].as_u64()==Some(at as u64) {batch.advance(1).unwrap();batch.cancel();break;}
    }
    batch
}

#[test]
fn drops_of_several_files_publish_one_addition() {
    for row in fixture()["batches"].as_array().unwrap() {
        let mut batch=drop_files(row);
        if !row["cancelIn"].is_null() {
            assert!(batch.awaiting().is_none() && batch.take().is_err() && batch.advance(1).is_err(),"{}",row["name"]);
            continue;
        }
        let result=batch.take().unwrap();
        let layers=result.layers.iter().map(|(_,index,layer)|{
            let written=serde_json::to_value(layer).unwrap();
            json!({"index":index,"id":written["id"],"matrix":matrix(&written["transform"])})
        }).collect::<Vec<_>>();
        assert_eq!(Value::from(layers),row["layers"],"{}",row["name"]);
        assert_eq!(result.selected.len(),result.layers.len());
        assert_eq!(spoken(result.notice.as_ref()),row["notice"],"{}",row["name"]);
    }
    for count in [0,PDF_BATCH_FILES+1] {assert!(PdfBatch::new(vec![None;count],None,PdfBatchPlacement::default(),Default::default(),1024).is_err());}
}

/// 🌳️ `depth` levels of arrays with `fanout` children each, one output per leaf.
fn bush(fanout:u64,depth:u64)->Value {
    if depth==0 {return json!({"kind":2,"domain":[0,1],"c0":[0],"c1":[1],"n":1});}
    json!({"kind":5,"functions":(0..fanout).map(|_|bush(fanout,depth-1)).collect::<Vec<_>>()})
}
#[test]
fn hostile_colour_functions_are_refused_and_counted() {
    for row in fixture()["hostile"].as_array().unwrap() {
        let tint=bush(row["fanout"].as_u64().unwrap(),row["depth"].as_u64().unwrap());
        let program:PdfPageProgram=serde_json::from_value(json!({"mediaBox":[0,0,100,100],"operators":[{"op":"cs","args":["spot"]},{"op":"scn","args":[1]},{"op":"re","args":[0,0,5,5]},{"op":"f"}],"resources":{"colorSpaces":{"spot":{"family":"separation","alternate":{"family":"gray"},"tint":tint}}}})).unwrap();
        let (document,dropped)=run(program,Default::default(),64).unwrap();
        assert_eq!(outlines(&document)[0]["fill"],row["fill"],"{}",row["name"]);
        assert_eq!(dropped,row["dropped"],"{}",row["name"]);
    }
}
