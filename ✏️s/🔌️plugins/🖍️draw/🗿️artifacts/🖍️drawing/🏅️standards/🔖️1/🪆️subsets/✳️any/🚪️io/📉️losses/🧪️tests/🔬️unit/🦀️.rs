//! 🧪️ The shared export-loss rule and fixture, held by the Rust implementation and read by `serde_json`.
use super::*;
use serde_json::{Value,json};

/// 🧫️ The language-neutral cases both implementations answer.
fn fixture()->Value{serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()}
/// 📚️ The array under `key`.
fn rows<'a>(value:&'a Value,key:&str)->&'a [Value]{value[key].as_array().unwrap()}
/// 🔘️ A boolean field.
fn flag(value:&Value,key:&str)->bool{value[key].as_bool().unwrap()}
/// 🔢️ A number field.
fn number(value:&Value)->u32{value.as_u64().unwrap()as u32}

#[test]
fn table_is_the_fixtures(){
 let fixture=fixture();
 assert_eq!(rows(&fixture,"rows").len(),EXPORT_NOTICES.len());
 for(expected,row)in rows(&fixture,"rows").iter().zip(&EXPORT_NOTICES){
  assert_eq!(expected["code"],row.code);
  assert_eq!(expected["en"],json!(row.en));
  assert_eq!(expected["de"],json!(row.de));
 }
}

#[test]
fn each_format_says_what_the_rule_names(){
 let fixture=fixture();
 let facts=&fixture["facts"];
 let mut tally=Tally::default();
 for layer in rows(facts,"layers"){layer_losses(LayerFacts{visible:flag(layer,"visible"),image:flag(layer,"image"),gradient_or_pattern_fill:flag(layer,"gradientOrPatternFill"),stroked:flag(layer,"stroked")},&mut tally);}
 for node in rows(facts,"nodes"){node_notices(NodeFacts{text:flag(node,"text"),image:flag(node,"image"),conic:number(&node["conic"]),patterns:number(&node["patterns"]),blur_starts:flag(node,"blurStarts"),faded:flag(node,"faded"),blended:flag(node,"blended"),softened:flag(node,"softened"),recoloured:flag(node,"recoloured")},&mut tally);}
 for(code,count)in facts["writer"].as_object().unwrap(){tally.add(code.rsplit('.').next().unwrap(),number(count));}
 let rule:Value=serde_json::from_str(include_str!("../../🧾️rule/🔣️.json")).unwrap();
 let formats=facts["said"].as_object().unwrap();
 assert_eq!(formats.len(),rule["formats"].as_object().unwrap().len());
 for(format,expected)in formats{
  assert_eq!(Value::Object(tally.said(format).map(|(code,count)|(code.to_string(),Value::from(count))).collect()),*expected,"{format}");
 }
}

#[test]
fn sentences_are_said_in_both_languages(){
 for case in rows(&fixture(),"sentences"){
  let notices:Vec<Notice>=rows(case,"counts").iter().map(|pair|Notice::new(pair[0].as_str().unwrap(),&[("count",pair[1].to_string())],"","")).collect();
  let said=export_sentence(&notices).map_or(Value::Null,|text|json!({"en":text.en,"de":text.de}));
  assert_eq!(said,case["expected"],"{}",case["name"]);
 }
}

#[test]
fn one_code_becomes_one_notice(){
 for case in rows(&fixture(),"notices"){
  let notice=export_notice(case["code"].as_str().unwrap(),number(&case["count"]));
  let said=notice.map_or(Value::Null,|notice|json!({"code":notice.code.0,"params":notice.params.0.into_iter().collect::<BTreeMap<_,_>>(),"text":{"en":notice.text.en,"de":notice.text.de}}));
  assert_eq!(said,case["expected"],"{}",case["name"]);
 }
}

#[test]
fn transparency_is_noticed_as_the_shared_cases_say(){
 for case in rows(&fixture(),"alpha"){
  let lines=rows(case,"rows");
  let width=lines[0].as_array().unwrap().len();
  let pixels:Vec<u8>=lines.iter().flat_map(|line|line.as_array().unwrap()).flat_map(|alpha|[0,0,0,number(alpha)as u8]).collect();
  let(format,transparent,count)=(case["format"].as_str().unwrap(),flag(case,"transparent"),pixels.len()/4);
  assert_eq!(alpha_notice(format,transparent,&pixels,width,0..count),case["said"].as_str(),"{}",case["name"]);
  assert_eq!((0..count).find_map(|at|alpha_notice(format,transparent,&pixels,width,at..at+1)),case["said"].as_str(),"{} in chunks",case["name"]);
 }
}

#[test]
fn every_code_at_once_fits_a_download_notice(){
 let notices:Vec<Notice>=EXPORT_NOTICES.iter().filter_map(|row|export_notice(row.code,1_000_000)).collect();
 assert_eq!(notices.len(),EXPORT_NOTICES.len());
 let all=export_sentence(&notices).unwrap();
 assert!(all.en.len()+1+all.de.len()<=fixture()["maximumBytes"].as_u64().unwrap()as usize);
}
