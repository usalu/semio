/** 🔒️ Detached reads remain bound to their native instance and host owner across every await. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readDetachedDocumentArchiveV1 } from "../🟦️.ts";
import fixture from "./ownership.json";

test("detached ownership, cancellation and fault follow the same neutral cases as an independent SQL oracle", async () => {
 const sql = new Database(":memory:");
 try { for (const row of fixture.cases) {
  const abort = new AbortController(), archiveFault = Error("archive-fault"), identityFault = Error("identity-fault"); let held = true, identityReads = 0, archiveReads = 0;
  if (row.change === "cancel-before") abort.abort();
  const plugin = {
   readAppDocumentIdentity: async (id: number) => {
    identityReads++;
    if (row.change === "identity-error-retired") { held = false; throw identityFault; }
    if (row.change === "identity-error") throw identityFault;
    const foreign = row.change === "foreign-before" || (row.change === "foreign-after" && identityReads > 1);
    return { app_instance_id: foreign ? id + 1 : id, parent_document_id: "x" };
   },
   readAppDocumentArchive: async (_id: number, signal?: AbortSignal) => {
    archiveReads++; expect(signal).toBe(abort.signal);
    if (row.change === "cancel-during") abort.abort();
    if (row.change === "owner-during") held = false;
    if (row.fault) throw archiveFault;
    return { parent_pack: [7], parent_spr: [8], members: [] };
   },
  };
  let result: string;
  try { result = (await readDetachedDocumentArchiveV1(plugin, 4, "x", abort.signal, () => held)) === null ? "null" : "bytes"; } catch (error) { expect(error, row.id).toBe(row.change === "identity-error" ? identityFault : archiveFault); result = "error"; }
  const expected = sql.query("select case when ?1 in ('foreign-before','foreign-after','cancel-before','cancel-during','owner-during','identity-error-retired') then 'null' when ?2 or ?1='identity-error' then 'error' else 'bytes' end as value").get(row.change, row.fault) as {value: string};
  expect([result, expected.value], row.id).toEqual([row.expected, row.expected]);
  if (["foreign-before", "cancel-before", "identity-error", "identity-error-retired"].includes(row.change)) expect(archiveReads, row.id).toBe(0);
 } } finally { sql.close(); }
});
