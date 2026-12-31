/** ⚖️ Archive comparison agrees with canonical encoded bytes and yields to cancellation. */
import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { sameOwnedArchiveV1 } from "../🟦️.ts";

test("compares complete archive against independent encoded-byte oracle", async () => {
 const base = { parent_pack: [1,2], parent_spr: [3], members: [{ ordinal: 1, reference: { artifact_id: "a", artifact_kind: "b", standard: "c", subset: "d" }, owner: { parent: { artifact_id: "e", artifact_kind: "f", standard: "g", subset: "h" }, slot: "i", child_id: "j" }, envelope_pack: [4,5] }] };
 const variants = [base, { ...base, parent_pack: [1,3] }, { ...base, parent_spr: [4] }, { ...base, members: [] }, { ...base, members: [{ ...base.members[0]!, ordinal: 2 }] }, { ...base, members: [{ ...base.members[0]!, reference: { ...base.members[0]!.reference, subset: "e" } }] }, { ...base, members: [{ ...base.members[0]!, envelope_pack: [4,6] }] }];
 for (const other of variants) expect(await sameOwnedArchiveV1(base, other, new AbortController().signal)).toBe(Buffer.from(encodeDocumentArchiveBytes(base)).equals(Buffer.from(encodeDocumentArchiveBytes(other))));
});

test("cancellation interrupts a long comparison", async () => {
 const archive = { parent_pack: new Uint8Array(8 * 1024 * 1024), parent_spr: [], members: [] };
 const controller = new AbortController();
 const result = sameOwnedArchiveV1(archive, archive, controller.signal);
 const reason = new Error("comparison cancelled");
 setTimeout(() => controller.abort(reason), 0);
 await expect(result).rejects.toBe(reason);
});
