"""⏳️ Writes the new files of the stage: the history retry module with its vectors, the scenario fixtures and the seal look vectors."""
import json, pathlib
ticket = pathlib.Path(__file__).parent
root = ticket / "stage" / "tree" / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
retry = root / "🎣️tiers/⏳️history-retry"
def text(path, body):
    path.parent.mkdir(parents=True, exist_ok=True); path.write_text(body)
def data(path, value): text(path, json.dumps(value, ensure_ascii=False, indent=2) + "\n")

data(retry / "🧬️schema/🔣️.json", {
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "semio.replica.history-retry.v1",
  "definitions": {
    "HistoryRetryPolicy": {
      "description": "EN: when a put without a base that is held because the committed history could not decide about it asks git again: `firstMilliseconds` after the first failure, each further failure multiplies the pause by `factor`, never longer than `maximumMilliseconds`; from `reportAttempts` failures on the held files are a finding (`history-unreadable`) and stay one until the history answers. The file is never given up: the objects that are missing may arrive at any time. DE: Wann ein Put ohne Basis, der zurückgehalten wird, weil die festgeschriebene Geschichte nicht über ihn entscheiden konnte, git erneut fragt: `firstMilliseconds` nach dem ersten Fehlschlag, jeder weitere vervielfacht die Pause um `factor`, nie länger als `maximumMilliseconds`; ab `reportAttempts` Fehlschlägen sind die zurückgehaltenen Dateien ein Befund (`history-unreadable`), bis die Geschichte antwortet. Die Datei wird nie aufgegeben: die fehlenden Objekte können jederzeit eintreffen.",
      "const": {"firstMilliseconds": 10000, "factor": 2, "maximumMilliseconds": 600000, "reportAttempts": 3}
    },
    "HistoryRetry": {
      "description": "EN: the failed questions about one path: their count, the time of the first and the time of the next question. DE: Die fehlgeschlagenen Fragen zu einem Pfad: ihre Zahl, die Zeit der ersten und die Zeit der nächsten Frage.",
      "type": "object", "additionalProperties": False, "required": ["attempts", "nextMs", "sinceMs"],
      "properties": {"attempts": {"type": "integer", "minimum": 1}, "sinceMs": {"type": "integer", "minimum": 0}, "nextMs": {"type": "integer", "minimum": 0}}
    },
    "HistoryRetryCase": {
      "description": "EN: one path over time: at `atMs` it is looked at, `due` is whether git is asked, `answered` whether git would decide, `row` what is remembered afterwards (null once it answered) and `reported` whether the path belongs to the finding. DE: Ein Pfad über die Zeit: bei `atMs` wird er angesehen, `due` ob git gefragt wird, `answered` ob git entscheiden würde, `row` was danach gemerkt ist (null nach einer Antwort) und `reported` ob der Pfad zum Befund gehört.",
      "type": "object", "additionalProperties": False, "required": ["name", "steps"],
      "properties": {"name": {"type": "string", "minLength": 1}, "steps": {"type": "array", "minItems": 1, "items": {
        "type": "object", "additionalProperties": False, "required": ["answered", "atMs", "due", "reported", "row"],
        "properties": {"atMs": {"type": "integer", "minimum": 0}, "due": {"type": "boolean"}, "answered": {"type": "boolean"}, "reported": {"type": "boolean"}, "row": {"anyOf": [{"type": "null"}, {"$ref": "#/definitions/HistoryRetry"}]}}}}}
    }
  }
})
def step(at, due, answered, row, reported=False): return {"atMs": at, "due": due, "answered": answered, "row": None if row is None else dict(zip(("attempts", "sinceMs", "nextMs"), row)), "reported": reported}
climb, at = [], 1000
for attempts, pause in enumerate([10000, 20000, 40000, 80000, 160000, 320000, 600000, 600000], 1):
    climb.append(step(at, True, False, (attempts, 1000, at + pause), attempts >= 3)); at += pause
data(retry / "🧪️tests/🧫️fixtures/🔣️.json", {"cases": [
  {"name": "a history that answers at once is never remembered", "steps": [step(1000, True, True, None)]},
  {"name": "the pause doubles up to the maximum and the third failure is reported", "steps": climb},
  {"name": "git is not asked again before the pause is over", "steps": [step(1000, True, False, (1, 1000, 11000)), step(1001, False, True, (1, 1000, 11000)), step(10999, False, True, (1, 1000, 11000)), step(11000, True, True, None)]},
  {"name": "an answer after a report ends the report and the next failure starts anew", "steps": [step(1000, True, False, (1, 1000, 11000)), step(11000, True, False, (2, 1000, 31000)), step(31000, True, False, (3, 1000, 71000), True), step(71000, True, True, None), step(72000, True, False, (1, 72000, 82000))]},
  {"name": "a clock that was set back never holds a path longer than the longest pause", "steps": [step(9000000, True, False, (1, 9000000, 9010000)), step(8500000, False, True, (1, 9000000, 9010000)), step(8000000, True, True, None)]}
]})
text(retry / "🦀️.rs", '''//! ⏳️ When a put that waits for the committed history asks git again, and when its wait is reported (twin of `🟦️.ts`).
//! @see ./🧬️schema/🔣️.json `HistoryRetryPolicy` (vectors `🧪️tests/🧫️fixtures/🔣️.json`)

use serde_json::Value;
use std::sync::LazyLock;

static POLICY: LazyLock<[u64; 4]> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("history retry schema");
    ["firstMilliseconds", "factor", "maximumMilliseconds", "reportAttempts"].map(|key| schema["definitions"]["HistoryRetryPolicy"]["const"][key].as_u64().expect("history retry policy"))
});

/// ⏳️ The failed questions about one path (schema `HistoryRetry`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryRetry { pub attempts: u64, pub since_ms: u64, pub next_ms: u64 }

/// ⏰️ Whether git is asked about a path at `now`: nothing failed yet, the pause is over, or the clock was set back by more than the longest pause.
pub fn history_due(row: Option<&HistoryRetry>, now: u64) -> bool { row.is_none_or(|row| now >= row.next_ms || row.next_ms - now > POLICY[2]) }

/// 📈️ What is remembered after a question at `now` that git did not decide.
pub fn history_failed(row: Option<&HistoryRetry>, now: u64) -> HistoryRetry {
    let [first, factor, maximum, _] = *POLICY;
    let attempts = row.map_or(0, |row| row.attempts) + 1;
    let pause = (1..attempts).try_fold(first, |pause, _| pause.checked_mul(factor).filter(|pause| *pause < maximum)).unwrap_or(maximum);
    HistoryRetry { attempts, since_ms: row.map_or(now, |row| row.since_ms), next_ms: now.saturating_add(pause) }
}

/// 📣️ Whether the wait of a path belongs to the `history-unreadable` finding.
pub fn history_reported(row: &HistoryRetry) -> bool { row.attempts >= POLICY[3] }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
''')
text(retry / "🧪️tests/🦀️.rs", '''//! 🧪️ Plays the shared vectors of the history retry.
//! @see ./🧫️fixtures/🔣️.json

use super::*;

#[test]
fn the_history_retry_follows_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut row: Option<HistoryRetry> = None;
        for step in case["steps"].as_array().unwrap() {
            let now = step["atMs"].as_u64().unwrap();
            let due = history_due(row.as_ref(), now);
            assert_eq!(due, step["due"].as_bool().unwrap(), "{}: {step}", case["name"]);
            if due { row = if step["answered"].as_bool().unwrap() { None } else { Some(history_failed(row.as_ref(), now)) }; }
            let expected = step["row"].as_object().map(|each| HistoryRetry { attempts: each["attempts"].as_u64().unwrap(), since_ms: each["sinceMs"].as_u64().unwrap(), next_ms: each["nextMs"].as_u64().unwrap() });
            assert_eq!(row, expected, "{}: {step}", case["name"]);
            assert_eq!(row.as_ref().is_some_and(history_reported), step["reported"].as_bool().unwrap(), "{}: {step}", case["name"]);
        }
    }
}
''')
text(retry / "🟦️.ts", '''/** ⏳️ When a put that waits for the committed history asks git again, and when its wait is reported (twin of `🦀️.rs`).
 * @see ./🧬️schema/🔣️.json `HistoryRetryPolicy` */
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const HISTORY_RETRY_POLICY_V1=schema.definitions.HistoryRetryPolicy.const;

/** ⏳️ The failed questions about one path (schema `HistoryRetry`). */
export type HistoryRetryV1=Readonly<{attempts:number;sinceMs:number;nextMs:number}>;

/** ⏰️ Whether git is asked about a path at `now`: nothing failed yet, the pause is over, or the clock was set back by more than the longest pause. */
export const historyDueV1=(row:HistoryRetryV1|undefined,now:number):boolean=>row===undefined||now>=row.nextMs||row.nextMs-now>HISTORY_RETRY_POLICY_V1.maximumMilliseconds;

/** 📈️ What is remembered after a question at `now` that git did not decide. */
export function historyFailedV1(row:HistoryRetryV1|undefined,now:number):HistoryRetryV1{
 const {firstMilliseconds,factor,maximumMilliseconds}=HISTORY_RETRY_POLICY_V1,attempts=(row?.attempts??0)+1;
 return {attempts,sinceMs:row?.sinceMs??now,nextMs:now+Math.min(maximumMilliseconds,firstMilliseconds*factor**(attempts-1))};
}

/** 📣️ Whether the wait of a path belongs to the `history-unreadable` finding. */
export const historyReportedV1=(row:HistoryRetryV1):boolean=>row.attempts>=HISTORY_RETRY_POLICY_V1.reportAttempts;
''')
text(retry / "🧪️tests/🟦️.test.ts", '''/** ⏳️ Contract: the history retry agrees on every shared vector with the schema and with an independent SQLite calculation.
 * @see ../🧬️schema/🔣️.json `HistoryRetryCase` */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {HISTORY_RETRY_POLICY_V1,historyDueV1,historyFailedV1,historyReportedV1,type HistoryRetryV1} from "../🟦️.ts";

for(const row of fixture.cases)test(row.name,()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/HistoryRetryCase"}),db=new Database(":memory:"),{firstMilliseconds:first,factor,maximumMilliseconds:maximum,reportAttempts}=HISTORY_RETRY_POLICY_V1;
 try{
  expect(validate(row)).toBe(true);
  let held:HistoryRetryV1|undefined;
  for(const step of row.steps){
   const oracle=db.query("WITH RECURSIVE pause(n,ms) AS (SELECT 1,?4 UNION ALL SELECT n+1,min(?6,ms*?5) FROM pause WHERE n<=coalesce(?1,0)) SELECT (?2 IS NULL OR ?3>=?2 OR ?2-?3>?6) due,?3+(SELECT ms FROM pause WHERE n=coalesce(?1,0)+1) next").get(held?.attempts??null,held?.nextMs??null,step.atMs,first,factor,maximum) as {due:number;next:number};
   const due=historyDueV1(held,step.atMs);
   expect(due).toBe(step.due);expect(Boolean(oracle.due)).toBe(step.due);
   if(due)held=step.answered?undefined:historyFailedV1(held,step.atMs);
   if(due&&!step.answered)expect(oracle.next).toBe(held!.nextMs);
   expect(held??null).toEqual(step.row);
   expect(held!==undefined&&historyReportedV1(held)).toBe(step.reported);
   expect(held!==undefined&&held.attempts>=reportAttempts).toBe(step.reported);
  }
 }finally{db.close();}
});
''')
fixtures = root / "🔁️replica/⚙️engine/🧪️tests/🧫️fixtures"
def look(at, blocked, sent, reported, restore=False): return {"atMs": at, "restore": restore, "sent": sent, "held": blocked, "reported": reported}
data(fixtures / "⏳️history-retry.json", {
  "description": "EN: a committed file without a base while the newest tree of its folder is missing: `restore` puts the tree back before the look, `atMs` counts from the first look. DE: Eine festgeschriebene Datei ohne Basis, solange der neueste Baum ihres Ordners fehlt.",
  "committed": {"area/kept.ts": "committed and unchanged\n"}, "later": {"area/later.ts": "a later commit\n"}, "lost": "area", "path": "area/kept.ts", "fresh": "area/fresh.ts",
  "cases": [
    {"name": "git is asked again only after the pause, although the tree is back", "looks": [look(0, True, False, False), look(5000, True, False, False, True), look(10000, False, True, False)]},
    {"name": "the third failure is reported and the answer ends the report", "looks": [look(0, True, False, False), look(10000, True, False, False), look(30000, True, False, True), look(60000, True, False, True, True), look(70000, False, True, False)]}
  ]})
data(fixtures / "🔏️held-ground.json", {
  "description": "EN: the paths a replica with a closed publish ground is asked to publish: those that differ from what it published or applied come back as `retry` and are published once the ground is ok. DE: Die Pfade, die eine Replik mit geschlossenem Veröffentlichungsgrund veröffentlichen soll: die abweichenden kommen als `retry` zurück und werden veröffentlicht, sobald der Grund offen ist.",
  "ignore": "ignored/\n",
  "before": {"kept.txt": "kept\n", "edited.txt": "old\n", "gone.txt": "gone\n"},
  "write": {"edited.txt": "new content\n", "made/now/created.txt": "created\n", "ignored/scratch.txt": "scratch\n"},
  "remove": ["gone.txt"],
  "asked": ["edited.txt", "gone.txt", "ignored/scratch.txt", "kept.txt", "made/now/created.txt", "never.txt"],
  "retry": ["edited.txt", "gone.txt", "made/now/created.txt"]
})
a, b, c = "a" * 64, "b" * 64, "c" * 64
data(root / "🔁️replica/🔄️native/🧪️tests/🧫️fixtures/🔏️seal-look.json", {
  "description": "EN: whether the store holds the seal of a binary: `named` is the snapshot of the sources the binary was built from, a seal is `holds` (closed, names the binary), `other` (closed, names another), `none` (no seal), `broken` (no closed seal) or `unreadable`; `look` is `sealed`, `unsealed` or `unreadable` (nobody can say). DE: Ob der Store das Siegel einer Binärdatei enthält.",
  "cases": [
    {"name": "an empty store seals nothing", "named": None, "snapshots": {}, "look": "unsealed"},
    {"name": "the named snapshot answers although another seal cannot be read", "named": a, "snapshots": {a: "holds", b: "unreadable"}, "look": "sealed"},
    {"name": "a build without a name is found among all snapshots", "named": None, "snapshots": {a: "none", b: "other", c: "holds"}, "look": "sealed"},
    {"name": "the named snapshot is missing, another one holds the binary", "named": a, "snapshots": {b: "holds"}, "look": "sealed"},
    {"name": "an unreadable named seal is no answer", "named": a, "snapshots": {a: "unreadable", b: "other"}, "look": "unreadable"},
    {"name": "an unreadable seal beside others is no answer", "named": None, "snapshots": {a: "other", b: "unreadable"}, "look": "unreadable"},
    {"name": "an unreadable seal does not hide the one that holds the binary", "named": a, "snapshots": {a: "unreadable", b: "holds"}, "look": "sealed"},
    {"name": "every seal was read and none holds the binary", "named": a, "snapshots": {a: "other", b: "none", c: "broken"}, "look": "unsealed"}
  ]})
