import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";

const [source, fixture, generated] = process.argv.slice(2);
const [, ...lines] = readFileSync(fixture, "utf8").trimEnd().split("\n");
const cases = lines.map(line => line.split("\t"));
const db = new DatabaseSync(":memory:");
const reference = db.prepare(`
  WITH input(request, running, visible, prior) AS (VALUES (?, ?, ?, ?)),
       candidates(can_retire) AS (
         SELECT prior = 1 AND (request = 'export' OR
                               (running = 'preview' AND visible = 0)) FROM input
       )
  SELECT can_retire AS admitted, NOT can_retire AS kept FROM candidates
`);
for (const [name, request, running, claimed, prior, admitted, kept] of cases) {
  const oracle = reference.get(request, running, +claimed, +prior);
  assert.deepEqual([oracle.admitted, oracle.kept], [+admitted, +kept], name);
}
db.close();
console.log(`SQLite agreed with ${cases.length} neutral scheduling cases`);

const body = /^    fn admits\([^\n]*\n[^]*?^    \}$/mu.exec(readFileSync(source, "utf8"))?.[0];
assert.ok(body, "CardHost admission method");
const call = body.includes("key: &CardKey") ? "host.admits(&candidate)" : "host.admits()";
writeFileSync(generated, String.raw`
use std::collections::{HashMap, HashSet};
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct CardKey { id: u32, step: Option<i32> }
struct Slot { job: Option<()>, pass: u64, used: u64, owners: HashSet<u32> }
struct CardHost { slots: HashMap<CardKey, Slot>, pass: u64, total: [usize; 2], pending_capacity: usize }
impl CardHost {
    fn remove(&mut self, key: &CardKey) {
        self.slots.remove(key).unwrap();
        self.total[1] -= 100;
    }
` + body + String.raw`
}
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let cases = std::fs::read_to_string(path).unwrap();
    for line in cases.lines().skip(1) {
        let [name, request, running, claim, prior, admitted, kept]: [&str; 7] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let first = CardKey { id: 1, step: (running == "preview").then_some(0) };
        let candidate = CardKey { id: 2, step: (request == "preview").then_some(0) };
        let slot = Slot { job: Some(()), pass: if prior == "1" { 1 } else { 2 }, used: 1, owners: if claim == "1" { HashSet::from([1]) } else { HashSet::new() } };
        let mut host = CardHost { slots: HashMap::from([(first.clone(), slot)]), pass: 2, total: [0, 100], pending_capacity: 100 };
        let actual = ` + call + String.raw`;
        assert_eq!((actual, host.slots.contains_key(&first)), (admitted == "1", kept == "1"), "{name}");
    }
}
`);
