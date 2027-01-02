import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";
import vectors from "./bim-pane-lifecycle-owner.vectors.json";

const stage = new URL("./🗑️generated/bim-pane-lifecycle-owner-stage/", import.meta.url);

test("frozen guest owner review retains the disabled scheduler and emits its native fixture harness", async () => {
    const bytes = readFileSync(new URL("review.json", stage));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe("cf0bc02239ec86214e0d13e9ddf2ae0b22bd661928468c617facd4be6e37515b");
    const rows = JSON.parse(bytes.toString()).changes;
    const source = rows.find((row: { path: string }) => row.path.endsWith("pane-lifecycle-owner.rs"));
    const guest = readFileSync(new URL(source.after, stage));
    const dispatcher = readFileSync(new URL(rows.find((row: { path: string }) => row !== source).after, stage), "utf8");
    expect(Bun.SHA256.hash(guest, "hex")).toBe(source.after);
    expect(dispatcher).toContain("const PANE_POLL_SCHEDULER_ENABLED: bool = false;");
    expect(dispatcher).toContain("mod pane_lifecycle_owner;");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
    const tree = parser.parse(guest.toString());
    expect(tree?.rootNode.hasError()).toBe(false);
    tree?.delete();
    const cases = vectors.map(([op, slot, a, i, g, w, k, kind, s, e, expected]) =>
        `fixture(${JSON.stringify(op)}, ${JSON.stringify(slot)}, ${a}, ${i}, ${g}, ${JSON.stringify(w)}, ${JSON.stringify(k)}, ${JSON.stringify(kind)}, ${s}, ${e}, ${JSON.stringify(expected)}, &mut panes, &mut work);`).join("\n");
    const custody = readFileSync(new URL("./bim-pane-poll-custody.rs", import.meta.url), "utf8");
    writeFileSync(new URL("lifecycle-harness.rs", stage), `
mod pane_poll_custody { ${custody} }
mod pane_lifecycle_owner { ${guest} }
use pane_poll_custody::{PanePollFact, PanePollKind, PanePollOwner, PanePollText};
use pane_lifecycle_owner::{PaneLifecycleOwner, PaneWork};
use std::num::NonZeroU64;
use std::collections::BTreeMap;

fn text(id: &str) -> PanePollText { PanePollText::capture(id).unwrap() }
fn owner() -> PanePollOwner { PanePollOwner { activation: 7, instance: 3, guest: 9 } }

fn fixture(operation: &str, slot: &str, activation: u64, instance: u32, guest: u64, window: &str,
    kind_id: &str, kind: &str, sequence: u64, epoch: u64, expected: &str, panes: &mut BTreeMap<&str, PaneLifecycleOwner>, work: &mut Vec<PaneWork>) {
    let pane = panes.get_mut(slot).unwrap();
    let live = PanePollOwner { activation, instance, guest };
    let fact = PanePollFact { owner: owner(), window: text(window), kind_id: text(kind_id), sequence, epoch,
        kind: if kind == "mount" { PanePollKind::CommittedMount } else { PanePollKind::Retired } };
    let result = match operation {
        "offer" => format!("{:?}", pane.offer(live, &fact)).to_ascii_lowercase(),
        "fence" => pane.record_fence(live, &fact).to_string(),
        "commit" => pane.record_mount(live, &fact).to_string(),
        "admit" => pane.admit_work(live, &fact).map(|token| work.push(token)).is_some().to_string(),
        "return" => match pane.return_work(work.pop().unwrap()) {
            Ok(()) => "true".to_string(),
            Err(token) => { work.push(token); "false".to_string() }
        },
        "drain" => pane.record_drain(live, &fact).to_string(),
        "refuse" => pane.record_refusal(live, &fact).to_string(),
        "refresh" => pane.allows_refresh(live, &fact).to_string(),
        _ => panic!("unknown fixture operation"),
    };
    assert_eq!(expected, result, "{operation} {slot} {sequence}:{epoch}");
}

#[test]
fn language_neutral_lifecycle_fixtures() {
    let mut panes = BTreeMap::from([
        ("a", PaneLifecycleOwner::for_owned_window(owner(), text("a"), text("plan"), NonZeroU64::new(1).unwrap())),
        ("b", PaneLifecycleOwner::for_owned_window(owner(), text("b"), text("plan"), NonZeroU64::new(2).unwrap())),
    ]);
    let mut work = Vec::new();
    ${cases}
    assert!(work.is_empty());
}
`);
});

test("SQLite reproduces admission, exact replay, drain, refusal, and pane isolation", () => {
    using db = new Database(":memory:");
    db.exec(`
        CREATE TABLE pane (id TEXT PRIMARY KEY, phase TEXT DEFAULT 'vacant', sequence INTEGER DEFAULT 0,
            epoch INTEGER DEFAULT 0, kind TEXT DEFAULT 'mount');
        CREATE TABLE obligation (token INTEGER PRIMARY KEY, pane TEXT REFERENCES pane(id));
        INSERT INTO pane(id) VALUES ('a'), ('b');
    `);
    const status = db.query(`
        SELECT CASE
            WHEN :activation <> 7 OR :instance <> 3 OR :guest <> 9 OR :window <> id OR :kind_id <> 'plan' THEN 'foreign'
            WHEN sequence = :sequence AND epoch = :epoch AND kind = :kind THEN
                CASE phase WHEN 'mounted' THEN 'applied' WHEN 'retired' THEN 'applied'
                    WHEN 'rejected' THEN 'rejected' ELSE 'pending' END
            WHEN :sequence = sequence + 1 AND (
                (:kind = 'mount' AND :epoch = :sequence AND phase IN ('vacant', 'retired')) OR
                (:kind = 'retire' AND :epoch = epoch AND phase = 'mounted')
            ) THEN 'started'
            ELSE 'outoforder'
        END AS status FROM pane WHERE id = :id
    `);
    const start = db.query(`UPDATE pane SET phase = CASE :kind WHEN 'mount' THEN 'mounting' ELSE 'retiring' END,
        sequence = :sequence, epoch = :epoch, kind = :kind WHERE id = :id`);
    const current = "id = :id AND sequence = :sequence AND epoch = :epoch AND kind = :kind";
    const fence = db.query(`UPDATE pane SET phase = CASE phase WHEN 'mounting' THEN 'mount-fenced' ELSE 'fenced' END
        WHERE ${current} AND phase IN ('mounting','retiring')`);
    const commit = db.query(`UPDATE pane SET phase = 'mounted' WHERE ${current} AND phase = 'mount-fenced'`);
    const drain = db.query(`UPDATE pane SET phase = 'retired' WHERE ${current} AND phase = 'fenced'
        AND NOT EXISTS (SELECT 1 FROM obligation WHERE pane = :id)`);
    const refuse = db.query(`UPDATE pane SET phase = 'rejected' WHERE ${current} AND phase IN ('mounting','mount-fenced','retiring','fenced')`);
    const refresh = db.query(`SELECT TRUE FROM pane WHERE ${current} AND phase = 'mounted' AND kind = 'mount'`);
    const admit = db.query("INSERT INTO obligation(pane) VALUES (?)");
    const returnWork = db.query("DELETE FROM obligation WHERE token = (SELECT MAX(token) FROM obligation) AND pane = ?");
    for (const [operation, id, activation, instance, guest, window, kind_id, kind, sequence, epoch, expected] of vectors) {
        const scope = { ":id": id, ":sequence": sequence, ":epoch": epoch, ":kind": kind };
        const args = { ...scope, ":activation": activation, ":instance": instance, ":guest": guest, ":window": window, ":kind_id": kind_id };
        const result = (status.get(args) as { status: string }).status;
        if (operation === "offer") {
            expect(result).toBe(expected);
            if (result === "started") start.run(scope);
            continue;
        }
        let changed = false;
        if (result !== "foreign") {
            if (operation === "fence") changed = fence.run(scope).changes === 1;
            if (operation === "commit") changed = commit.run(scope).changes === 1;
            if (operation === "admit" && refresh.get(scope)) changed = admit.run(id).changes === 1;
            if (operation === "return") changed = returnWork.run(id).changes === 1;
            if (operation === "drain") changed = drain.run(scope).changes === 1;
            if (operation === "refuse") changed = refuse.run(scope).changes === 1;
            if (operation === "refresh") changed = !!refresh.get(scope);
        }
        expect(String(changed)).toBe(expected);
    }
});
