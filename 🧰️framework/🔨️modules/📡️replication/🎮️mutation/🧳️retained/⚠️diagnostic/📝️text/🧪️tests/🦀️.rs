use super::DiagnosticTextReader;
use semio_framework_value_paged_text::paged_text::TextReadView;

#[test]
fn text_reader_counts_only_paid_actual_utf8_bytes(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let input=row["text"].as_str().unwrap();let expected=row["expected"].as_str().unwrap();let body=row["body"].as_u64().unwrap() as usize;let view=TextReadView::from_str(input);let mut reader=DiagnosticTextReader::default();let mut output=String::with_capacity(input.len());let mut copied=0;
  for _ in 0..100{let(demand,work)=reader.quote(view,body,4096).unwrap();assert!(work>0);let step=reader.append(view,body,work,&mut output).unwrap();assert!(step.copied<=demand.copy_bytes);assert!(step.work<=work);copied+=step.copied;if step.finished{break}}
  assert_eq!(copied,input.len());assert_eq!(output,expected);
 }
}

#[test]
fn text_reader_refuses_changed_identity_and_insufficient_work(){
 let first=String::from("abc");let second=String::from("abc");let mut reader=DiagnosticTextReader::default();let mut output=String::with_capacity(3);
 let original=TextReadView::from_str(&first);assert_eq!(reader.quote(original,1,0).unwrap().1,0);assert_eq!(reader.append(original,1,0,&mut output).unwrap().work,0);
 assert_eq!(reader.append(original,1,2,&mut output).unwrap().copied,1);assert!(reader.quote(TextReadView::from_str(&second),1,2).is_err());
}
