use super::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

#[derive(Default)]
struct Counts {
    opened: RefCell<Vec<String>>,
    closed: RefCell<Vec<String>>,
    held: RefCell<BTreeSet<String>>,
    reads: Cell<u64>,
}

struct Reader {
    revision: String,
    bytes: Vec<u8>,
    counts: Rc<Counts>,
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.counts.closed.borrow_mut().push(self.revision.clone());
    }
}

impl HeadReader for Reader {
    fn length(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read(&mut self, offset: u64, page: &mut [u8]) -> Result<Page, Refusal> {
        if self.counts.held.borrow().contains(&self.revision) {
            return Ok(Page::Pending);
        }
        self.counts.reads.set(self.counts.reads.get() + 1);
        let rest = &self.bytes[offset as usize..];
        let count = rest.len().min(page.len());
        page[..count].copy_from_slice(&rest[..count]);
        Ok(Page::Ready(count))
    }
}

struct Store {
    documents: BTreeMap<String, serde_json::Value>,
    deleted: BTreeSet<String>,
    counts: Rc<Counts>,
}

impl HeadSource for Store {
    type Opening = serde_json::Value;
    type Reader = Reader;

    fn head(&mut self, target: &Target) -> Result<PersistedHead<serde_json::Value>, Refusal> {
        let missing = if self.deleted.contains(&target.artifact_id) { Refusal::TargetDeleted } else { Refusal::TargetUnavailable };
        let document = self.documents.get(&target.artifact_id).ok_or(missing)?;
        Ok(PersistedHead { dialect: dialect(&document["dialect"]), revision: text(&document["revision"]), opening: document.clone() })
    }

    fn open(&mut self, _: &Target, document: serde_json::Value, _: &dyn Fn() -> bool) -> Result<Reader, Refusal> {
        let revision = text(&document["revision"]);
        self.counts.opened.borrow_mut().push(revision.clone());
        Ok(Reader { revision, bytes: bytes(&document["bytes"]), counts: self.counts.clone() })
    }
}

fn store(documents: BTreeMap<String, serde_json::Value>, counts: &Rc<Counts>) -> Store {
    Store { documents, deleted: BTreeSet::new(), counts: counts.clone() }
}

fn text(value: &serde_json::Value) -> String {
    value.as_str().unwrap().to_string()
}

fn number(value: &serde_json::Value) -> u64 {
    value.as_u64().unwrap()
}

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|byte| number(byte) as u8).collect()
}

fn dialect(value: &serde_json::Value) -> Dialect {
    Dialect { artifact_kind: text(&value["artifactKind"]), standard: text(&value["standard"]), subset: text(&value["subset"]) }
}

#[test]
fn shared_transcripts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let limits = &fixture["limits"];
    let limits = Limits { page_bytes: number(&limits["pageBytes"]) as usize, maximum_bytes: number(&limits["maximumBytes"]), maximum_pending: number(&limits["maximumPending"]) as usize, maximum_actors: number(&limits["maximumActors"]) as usize };
    for law in fixture["cases"].as_array().unwrap() {
        let counts = Rc::new(Counts::default());
        let documents = law["store"].as_object().unwrap().iter().map(|(id, document)| (id.clone(), document.clone())).collect();
        let mut reads = LinkedReads::new(store(documents, &counts), limits);
        let mut names: Vec<(String, Waiter)> = Vec::new();
        let mut completions = Vec::new();
        for action in law["steps"].as_array().unwrap() {
            let (kind, value) = action.as_object().unwrap().iter().next().unwrap();
            match kind.as_str() {
                "request" => {
                    let waiter = Waiter { owner: number(&value["owner"]), request: names.len() as u64 };
                    names.push((text(&value["reader"]), waiter));
                    reads.request(waiter, Target { artifact_id: text(&value["artifact"]), dialect: dialect(&value["dialect"]), pin: Pin::Head });
                }
                "step" => (0..number(value)).for_each(|_| completions.extend(reads.step(&|| false))),
                "run" => {
                    while !reads.is_idle() {
                        completions.extend(reads.step(&|| false));
                    }
                }
                "cancel" => reads.cancel(names.iter().find(|(name, _)| *name == text(value)).unwrap().1),
                "retire" => reads.retire(number(value)),
                "delete" => {
                    let source = reads.source_mut();
                    source.documents.remove(&text(value));
                    source.deleted.insert(text(value));
                }
                "write" => drop(reads.source_mut().documents.insert(text(&value["artifact"]), value["document"].clone())),
                other => panic!("unknown step {other}"),
            }
        }
        let answered: Vec<serde_json::Value> = completions
            .iter()
            .map(|completion| {
                let name = &names.iter().find(|(_, waiter)| *waiter == completion.waiter).unwrap().0;
                match &completion.result {
                    Ok(bytes) => serde_json::json!({ "reader": name, "bytes": bytes.to_vec() }),
                    Err(refusal) => serde_json::json!({ "reader": name, "refusal": refusal.code() }),
                }
            })
            .collect();
        let actual = serde_json::json!({ "completions": answered, "opens": counts.opened.borrow().len(), "closes": counts.closed.borrow().len(), "reads": counts.reads.get() });
        assert_eq!(actual, law["expect"], "{}", law["name"]);
    }
}

const BROWSER_CASES: &str = include_str!("../../👷️worker/🧷️actor-reservation/🔗️linked-read/🪟️closed-target/🧪️tests/🔣️.json");
const BROWSER_POLICY: &str = include_str!("../../👷️worker/🧷️actor-reservation/🔗️linked-read/🪟️closed-target/🔣️.json");

fn settle(reads: &mut LinkedReads<Store>, completions: &mut Vec<Completion>) {
    (0..8).for_each(|_| completions.extend(reads.step(&|| false)));
}

#[test]
fn browser_closed_target_cases() {
    let fixture: serde_json::Value = serde_json::from_str(BROWSER_CASES).unwrap();
    let document = |name: &str| {
        let mut document = fixture[name].clone();
        document["dialect"] = fixture["dialect"].clone();
        document
    };
    let id = text(&fixture["artifactId"]);
    for law in fixture["cases"].as_array().unwrap() {
        let counts = Rc::new(Counts::default());
        counts.held.borrow_mut().extend(["first", "second"].map(|name| text(&fixture[name]["revision"])));
        let head = text(&law["head"]);
        let documents = BTreeMap::from_iter((head == "first").then(|| (id.clone(), document("first"))));
        let mut source = store(documents, &counts);
        if head == "deleted" {
            source.deleted.insert(id.clone());
        }
        let mut reads = LinkedReads::new(source, Limits::default());
        let mut names: Vec<String> = Vec::new();
        let mut completions = Vec::new();
        for action in law["steps"].as_array().unwrap() {
            let (verb, name) = (text(&action[0]), text(&action[1]));
            match verb.as_str() {
                "read" => {
                    let mut wanted = dialect(&fixture["dialect"]);
                    if let Some(standard) = law["wanted"].as_str() {
                        wanted.standard = standard.to_string();
                    }
                    reads.request(Waiter { owner: names.len() as u64, request: 0 }, Target { artifact_id: id.clone(), dialect: wanted, pin: Pin::Head });
                    names.push(name);
                }
                "cancel" => reads.cancel(Waiter { owner: names.iter().position(|held| *held == name).unwrap() as u64, request: 0 }),
                "edit" => drop(reads.source_mut().documents.insert(id.clone(), document("second"))),
                "finish" => drop(counts.held.borrow_mut().remove(&name)),
                other => panic!("unknown verb {other}"),
            }
            settle(&mut reads, &mut completions);
        }
        let results: BTreeMap<String, String> = completions
            .iter()
            .map(|completion| {
                let result = match &completion.result {
                    Ok(answer) => ["first", "second"].into_iter().find(|name| bytes(&fixture[*name]["bytes"]) == answer.to_vec()).map(|name| text(&fixture[name]["revision"])).unwrap(),
                    Err(refusal) => refusal.code().to_string(),
                };
                (names[completion.waiter.owner as usize].clone(), result)
            })
            .collect();
        let actual = serde_json::json!({ "results": results, "opened": *counts.opened.borrow(), "closed": *counts.closed.borrow() });
        assert_eq!(actual, serde_json::json!({ "results": law["results"], "opened": law["opened"], "closed": law["closed"] }), "{}", law["name"]);
    }
}

#[test]
fn every_refusal_has_the_browser_texts() {
    let policy: serde_json::Value = serde_json::from_str(BROWSER_POLICY).unwrap();
    assert_eq!(policy["refusals"].as_object().unwrap().len(), Refusal::ALL.len());
    assert_eq!(number(&policy["maximumActors"]) as usize, Limits::default().maximum_actors);
    for refusal in Refusal::ALL {
        assert_eq!(policy["refusals"][refusal.code()]["en"], refusal.text(Language::En));
        assert_eq!(policy["refusals"][refusal.code()]["de"], refusal.text(Language::De));
    }
}
