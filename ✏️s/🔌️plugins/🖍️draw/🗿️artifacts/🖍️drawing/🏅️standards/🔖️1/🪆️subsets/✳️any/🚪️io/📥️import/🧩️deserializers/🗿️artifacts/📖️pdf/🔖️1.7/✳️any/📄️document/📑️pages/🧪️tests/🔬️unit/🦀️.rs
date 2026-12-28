//! 🧪️ Page ranges, grid, list keys and texts against the shared cases.
use serde_json::{json,Value};
use semio_ui_locale::{Locale,LocalizedLabel,Terminology};
use super::{choice_key,format_pages,page_grid,page_row,pages_confirm,pages_left_out,pages_summary,parse_pages,PdfChoiceOutcome,PdfPageChoice};

fn fixture()->Value {serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()}
fn number(value:&Value)->usize {value.as_u64().unwrap() as usize}
fn pair(value:&Value)->[f64;2] {[value[0].as_f64().unwrap(),value[1].as_f64().unwrap()]}
fn list(value:&Value)->Vec<usize> {value.as_array().unwrap().iter().map(number).collect()}
fn spoken(label:&LocalizedLabel,row:&Value) {
    assert_eq!(label.resolve(Terminology::Native,Locale::En),row["en"].as_str().unwrap());
    assert_eq!(label.resolve(Terminology::Native,Locale::De),row["de"].as_str().unwrap());
}

#[test]
fn typed_pages() {
    for row in fixture()["parse"].as_array().unwrap() {
        let parsed=parse_pages(row["text"].as_str().unwrap(),number(&row["count"]));
        match row["refusal"].as_str() {
            Some(code)=>assert_eq!(parsed.map_err(|refusal|refusal.code()),Err(code),"{row}"),
            None=>assert_eq!(parsed,Ok(list(&row["pages"])),"{row}"),
        }
    }
    for row in fixture()["format"].as_array().unwrap() {assert_eq!(format_pages(&list(&row["pages"])),row["text"].as_str().unwrap());}
}

#[test]
fn grid() {
    for row in fixture()["grid"].as_array().unwrap() {
        let sizes=row["sizes"].as_array().unwrap().iter().map(pair).collect::<Vec<_>>();
        let centre=(!row["centre"].is_null()).then(||pair(&row["centre"]));
        let corners=row["corners"].as_array().unwrap().iter().map(pair).collect::<Vec<_>>();
        assert_eq!(page_grid(&sizes,centre),corners,"{row}");
    }
}

#[test]
fn keys() {
    for row in fixture()["keys"].as_array().unwrap() {
        let mut choice=PdfPageChoice::new(number(&row["count"]));
        let mut outcome=None;
        for press in row["presses"].as_array().unwrap() {
            if let Some(key)=choice_key(press[0].as_str().unwrap(),press[1].as_bool().unwrap()) {outcome=choice.press(key);}
        }
        let left=match outcome {Some(PdfChoiceOutcome::Confirmed(pages))=>json!({"confirmed":pages}),Some(PdfChoiceOutcome::Cancelled)=>json!({"cancelled":true}),None=>Value::Null};
        assert_eq!(choice.chosen.iter().copied().collect::<Vec<_>>(),list(&row["chosen"]),"{row}");
        assert_eq!(choice.focus,number(&row["focus"]),"{row}");
        assert_eq!(left,row["outcome"],"{row}");
    }
}

#[test]
fn texts() {
    let texts=&fixture()["texts"];
    for row in texts["summary"].as_array().unwrap() {spoken(&pages_summary(number(&row["count"]),number(&row["chosen"])),row);}
    for row in texts["row"].as_array().unwrap() {spoken(&page_row(number(&row["page"]),number(&row["count"]),row["chosen"].as_bool().unwrap(),pair(&row["size"])),row);}
    for row in texts["confirm"].as_array().unwrap() {spoken(&pages_confirm(number(&row["chosen"])),row);}
    for row in texts["leftOut"].as_array().unwrap() {spoken(&pages_left_out(row["name"].as_str().unwrap(),number(&row["pages"])),row);}
}
