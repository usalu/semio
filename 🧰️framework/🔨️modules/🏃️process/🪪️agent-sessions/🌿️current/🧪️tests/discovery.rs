//! 🧪️ Tests lexical ancestry, repository selection and the absence of a worktree.
use super::*;

#[test]
fn scheduled_worktree_discovery() {
    let base=std::env::current_dir().unwrap().join("neutral-session-root");
    let rows:Vec<Value>=serde_json::from_str(include_str!("discovery.json")).unwrap();
    for row in rows {
        let start=base.join(row["cwd"].as_str().unwrap());
        let present=|name:&Path|row["markers"].as_array().unwrap().iter().any(|entry|base.join(entry.as_str().unwrap())==name);
        let expected=row["expected"].as_str().map(|name|base.join(name));
        assert_eq!(discover(&start,&present).unwrap(),expected,"{}",row["cwd"]);
    }
}
