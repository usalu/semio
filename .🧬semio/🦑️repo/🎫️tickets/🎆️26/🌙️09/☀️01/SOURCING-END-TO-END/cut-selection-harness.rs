use std::collections::BTreeSet;
struct Stock { id: String }
struct Curated { object_id: String }
struct CurationSnapshot { stock_extra: Vec<Stock>, curated: Vec<Curated> }
type SourcingMutation = String;
fn delete_curated_item(id: String) -> String { id }
fn document() -> CurationSnapshot { CurationSnapshot { stock_extra: ["beam-kvh-c24","beam-steel-hea160","beam-steel-ipe200"].iter().map(|id| Stock { id: id.to_string() }).collect(), curated: ["beam-kvh-c24","beam-steel-hea160","unstocked-curated"].iter().map(|id| Curated { object_id: id.to_string() }).collect() } }
pub fn cut(document: &CurationSnapshot, selected_ids: &[String]) -> Vec<SourcingMutation> {
    let stock: std::collections::BTreeSet<&str> = document.stock_extra.iter().map(|kind| kind.id.as_str()).collect();
    let selected: std::collections::BTreeSet<&str> = selected_ids.iter().map(String::as_str).collect();
    document.curated.iter().filter(|item| selected.contains(item.object_id.as_str()) && stock.contains(item.object_id.as_str())).map(|item| delete_curated_item(item.object_id.clone())).collect()
}
#[test] fn case_0() { let doc = document(); let selected = vec!["beam-kvh-c24".to_string(),"unstocked-curated".to_string()]; let expected = vec!["beam-kvh-c24".to_string()]; assert_eq!(cut(&doc, &selected), expected); }
#[test] fn case_1() { let doc = document(); let selected = vec!["unstocked-curated".to_string()]; let expected = vec![]; assert_eq!(cut(&doc, &selected), expected); }
#[test] fn case_2() { let doc = document(); let selected = vec!["beam-steel-hea160".to_string(),"beam-kvh-c24".to_string(),"beam-kvh-c24".to_string()]; let expected = vec!["beam-kvh-c24".to_string(),"beam-steel-hea160".to_string()]; assert_eq!(cut(&doc, &selected), expected); }
#[test] fn case_3() { let doc = document(); let selected = vec!["beam-steel-ipe200".to_string()]; let expected = vec![]; assert_eq!(cut(&doc, &selected), expected); }
