//! 🧪️ Chunked PNG filters agree with libvips and the whole-row reference.
use super::*;

#[test]
fn chunked_filters_match_independent_png_rows(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("png-filters.json")).unwrap();
 for row in fixture["rows"].as_array().unwrap(){
  let original:Vec<u8>=serde_json::from_value(row["encoded"].clone()).unwrap();let expected:Vec<u8>=serde_json::from_value(row["decoded"].clone()).unwrap();let previous:Option<Vec<u8>>=serde_json::from_value(row["previous"].clone()).unwrap();let filter=row["filter"].as_u64().unwrap() as u8;
  for chunk in 1..=original.len(){let mut actual=original.clone();let mut at=0;while at<actual.len(){let end=(at+chunk).min(actual.len());unfilter_range(filter,&mut actual,previous.as_deref(),4,at,end);at=end;}assert_eq!(actual,expected,"filter {filter}, chunk {chunk}");}
 }
}

#[test]
fn chunked_filters_match_whole_rows_across_pixel_widths(){
 for bpp in [1,2,3,4,6,8]{for filter in 0..=4{for with_previous in [false,true]{for length in 1..=65{
  let initial:Vec<u8>=(0..length).map(|i|((i*37+11)%256) as u8).collect();let old:Vec<u8>=(0..length).map(|i|((i*13+71)%256) as u8).collect();let previous=with_previous.then_some(old.as_slice());let mut expected=initial.clone();unfilter(filter,&mut expected,previous,bpp);
  for chunk in [1,2,3,7,32]{let mut actual=initial.clone();let mut at=0;while at<length{let end=(at+chunk).min(length);unfilter_range(filter,&mut actual,previous,bpp,at,end);at=end;}assert_eq!(actual,expected,"{bpp} {filter} {with_previous} {length} {chunk}");}
 }}}}
}
