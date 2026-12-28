import { expect, it, vi } from "vitest";
import { captureSupersedeTargetV1, deliverSupersedeArchiveV1 } from "../../🚧️supersede/owner.ts";
import rows from "./owner.json";

it.each(rows.flatMap(row => row.cancel ? ["decision", "transfer"].map(cancel => ({ ...row, cancel })) : [{ ...row, cancel: "" }]))("checks the captured document before delivery $instance $document $revision $alive $cancel", async row => {
  const task = new AbortController();
  const decision = new AbortController();
  const deliver = vi.fn();
  let active = true;
  let identity = { app_instance_id: 1, parent_document_id: "drawing", base_revision: 2n };
  const target = await captureSupersedeTargetV1({
    name: null, instanceId: 1, alive: () => active, identity: async () => identity, atRisk: async () => true,
    save: async (current, alive, revision) => {
      expect(revision).toBe(2n);
      await deliverSupersedeArchiveV1(current, alive, task.signal, deliver);
      return "saved";
    },
  });
  identity = { app_instance_id: row.instance, parent_document_id: row.document, base_revision: BigInt(row.revision) };
  active = row.alive;
  if (row.cancel === "decision") decision.abort();
  if (row.cancel === "transfer") task.abort();
  if (row.deliver) await expect(target.save(decision.signal)).resolves.toBe("saved");
  else await expect(target.save(decision.signal)).rejects.toThrow();
  expect(deliver).toHaveBeenCalledTimes(Number(row.deliver));
});
