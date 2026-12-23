//! 🔬️ The tree target reads over the language-agnostic fixture.

use super::*;
use serde_json::Value;

struct Fixture(Value);

impl Fixture {
    fn node(&self, path: &[usize]) -> Option<&Value> {
        path.iter().try_fold(&self.0, |rows, &index| rows.get(index)).filter(|_| path.is_empty())
    }

    fn rows(&self, path: &[usize]) -> Option<&Value> {
        path.iter().try_fold(&self.0, |rows, &index| rows.get(index)?.get(1))
    }
}

impl TreeTargetSource for Fixture {
    fn child_count(&self, path: &[usize]) -> usize {
        self.rows(path).and_then(Value::as_array).map_or(0, Vec::len)
    }

    fn label(&self, path: &[usize]) -> Option<String> {
        let (last, above) = path.split_last()?;
        self.rows(above)?.get(last)?.get(0)?.as_str().map(str::to_string)
    }

    fn id(&self, path: &[usize]) -> String {
        path.iter().fold(String::from("t"), |id, index| format!("{id}.{index}"))
    }

    fn path(&self, id: &str) -> Option<Vec<usize>> {
        id.strip_prefix("t.")?.split('.').map(|index| index.parse().ok()).collect()
    }
}

fn query(value: &Value) -> TreeTargetQuery {
    let ids = |value: &Value| value.as_array().expect("ids").iter().map(|id| id.as_str().expect("id").to_string()).collect();
    if let Some(page) = value.get("page") {
        return TreeTargetQuery::Page { from: page[0].as_u64().expect("from") as usize, count: page[1].as_u64().expect("count") as usize };
    }
    value.get("named").map_or_else(|| TreeTargetQuery::Span(ids(&value["span"])), |named| TreeTargetQuery::Named(ids(named)))
}

#[test]
fn reads_answer_as_the_fixture_says() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/tree-targets.json")).expect("fixture");
    let tree = Fixture(fixture["tree"].clone());
    for row in fixture["reads"].as_array().expect("reads") {
        let answer = read(&tree, &query(&row["query"]));
        let ids: Vec<&str> = answer.targets.iter().map(|target| target.id.as_str()).collect();
        assert_eq!(serde_json::json!(ids), row["ids"], "{}", row["id"]);
        assert_eq!(serde_json::json!(answer.more), row["more"], "{}", row["id"]);
    }
}

#[test]
fn a_page_of_a_huge_tree_visits_only_its_rows() {
    struct Wide(std::cell::Cell<usize>);
    impl TreeTargetSource for Wide {
        fn child_count(&self, path: &[usize]) -> usize {
            if path.is_empty() { usize::MAX } else { 0 }
        }
        fn label(&self, _path: &[usize]) -> Option<String> {
            self.0.set(self.0.get() + 1);
            Some(String::new())
        }
        fn id(&self, path: &[usize]) -> String {
            path[0].to_string()
        }
        fn path(&self, id: &str) -> Option<Vec<usize>> {
            Some(vec![id.parse().ok()?])
        }
    }
    let wide = Wide(std::cell::Cell::new(0));
    let page = read(&wide, &TreeTargetQuery::Page { from: 10, count: 5 });
    assert_eq!((page.targets.len(), page.more, wide.0.get()), (5, true, 5));
    let named = read(&wide, &TreeTargetQuery::Named(vec!["900000000".into()]));
    assert_eq!((named.targets.len(), wide.0.get()), (1, 6));
}
