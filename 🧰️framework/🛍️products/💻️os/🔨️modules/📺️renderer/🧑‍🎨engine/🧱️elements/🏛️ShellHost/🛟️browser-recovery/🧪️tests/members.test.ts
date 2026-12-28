import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { OwnedDocumentMemberPackEntry } from "@semio-tech/framework/wire-contracts";
import { documentLoadedWholeV1 } from "../🟦️.ts";
import corpus from "./members.json" with { type: "json" };

type Member = (typeof corpus.saved)[number];
const archive = (members: readonly Member[]) => ({ members: members.map(({ bytes, ...member }): OwnedDocumentMemberPackEntry => ({ ...member, envelope_pack: new Uint8Array(bytes) })) });

function oracle(saved: readonly Member[], held: readonly Member[] | null): boolean {
  if (held === null) return false;
  const db = new Database(":memory:");
  try {
    const columns = "artifact, kind, standard, subset, parent, parent_kind, parent_standard, parent_subset, slot, child";
    db.exec("create table saved (artifact, kind, standard, subset, parent, parent_kind, parent_standard, parent_subset, slot, child); create table held as select * from saved;");
    for (const [table, records] of [["saved", saved], ["held", held]] as const) {
      const insert = db.query(`insert into ${table} values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`);
      for (const { reference, owner } of records) {
        const { parent } = owner;
        insert.run(reference.artifact_id, reference.artifact_kind, reference.standard, reference.subset, parent.artifact_id, parent.artifact_kind, parent.standard, parent.subset, owner.slot, owner.child_id);
      }
    }
    const result = db.query(`select exists(select ${columns} from saved except select ${columns} from held) as missing`).get() as { missing: number };
    return result.missing === 0;
  } finally {
    db.close();
  }
}

test.each(corpus.cases)("$id", ({ held, expected }) => {
  expect(oracle(corpus.saved, held)).toBe(expected);
  expect(documentLoadedWholeV1(archive(corpus.saved), held === null ? null : archive(held))).toBe(expected);
});
