import { createHash } from "node:crypto";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const root = new URL("./", import.meta.url);
const source = resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts");
let text = await readFile(source, "utf8");
const hash = createHash("sha256").update(text).digest("hex");
if (hash !== "c73231af271ef1ec2a7e8a967d774a31c33d3d025e6da2635e7c2de08038c342") throw new Error(`owner preimage changed: ${hash}`);
function replace(before, after) {
  if (text.split(before).length !== 2) throw new Error("owner preimage is not unique");
  text = text.replace(before, after);
}
replace("  close(): Promise<void>;\n}>", "  close(): Promise<void>;\n  discardOwn(): Promise<void>;\n}>");
replace("    let release = (): void => {};", "    const receipts = new Map<number, string>();\n    const adoptions = new Set<Promise<DurableRecord[]>>();\n    let frozen = false, receiptOverflow = false, cutting: Promise<void> | undefined;\n    let release = (): void => {};");
replace(`      await transact("readwrite", async store => {
        for (const edit of added) {
          if (await request(store.index("entry").getKey(key(edit.id)))) continue;
          await request(store.add({ ...scope, writer: id, id: edit.id, dependencies: [...edit.dependencies], payload: edit.payload, pinned: (edit.blobs?.length ?? 0) > 0 } satisfies DurableRecord));
        }
      });`, `      const inserted = await transact("readwrite", async store => {
        const inserted: { sequence: number; id: string }[] = [];
        for (const edit of added) {
          if (await request(store.index("entry").getKey(key(edit.id)))) continue;
          const record = { ...scope, writer: id, id: edit.id, dependencies: [...edit.dependencies], payload: edit.payload, pinned: (edit.blobs?.length ?? 0) > 0 } satisfies DurableRecord;
          const sequence = await request<number>(store.add(record));
          inserted.push({ sequence, id: record.id });
        }
        return inserted;
      });
      for (const record of inserted) {
        if (receipts.size >= 4096) receiptOverflow = true;
        else receipts.set(record.sequence, record.id);
      }`);
replace("      append(edits) {\n", "      append(edits) {\n        if (frozen) throw new Error(\"outbox.writer-frozen\");\n");
replace("      remove(ids) {\n", "      remove(ids) {\n        if (frozen) throw new Error(\"outbox.writer-frozen\");\n");
replace("      async adopt() {\n        await locked;", "      adopt() {\n        if (frozen) return Promise.reject(new Error(\"outbox.writer-frozen\"));\n        const operation = (async () => {\n        await locked;");
replace("        return replayOrder(claimed.sort((left, right) => left.sequence! - right.sequence!));\n      },", "        return replayOrder(claimed.sort((left, right) => left.sequence! - right.sequence!));\n        })();\n        adoptions.add(operation);\n        void operation.then(() => adoptions.delete(operation), () => adoptions.delete(operation));\n        return operation;\n      },");
replace("      async settled() {", `      discardOwn() {
        if (frozen) return Promise.reject(new Error("outbox.writer-frozen"));
        frozen = true;
        cutting = (async () => {
        clearTimeout(retry);
        if (!locks) throw new Error("outbox.writer-lock-required");
        await locked;
        await Promise.all(adoptions);
        while (running) await running;
        clearTimeout(retry);
        if (failed || additions.size || removals.size) throw new Error("outbox.writer-unsettled");
        if (receiptOverflow) throw new Error("outbox.receipt-overflow");
        await transact("readwrite", async store => {
          const matches: number[] = [];
          for (const [sequence, receiptId] of receipts) {
            const row = await request<DurableRecord | undefined>(store.get(sequence));
            if (!row) continue;
            if (row.sequence !== sequence || row.user !== scope.user || row.document !== scope.document || row.writer !== id || row.id !== receiptId) throw new Error("outbox.receipt-changed");
            if (row.pinned) throw new Error("outbox.pinned-unsupported");
            matches.push(sequence);
          }
          for (const sequence of matches) await request(store.delete(sequence));
        });
        })();
        return cutting;
      },
      async settled() {`);
replace("      async close() {\n        while (running)", "      async close() {\n        frozen = true;\n        await cutting?.catch(() => undefined);\n        await Promise.allSettled(adoptions);\n        while (running)");
const output = new URL("🗑️generated/outbox-tab-receipts/", root);
await mkdir(output, { recursive: true });
await writeFile(new URL("owner.ts", output), text);
console.log(`materialized ${hash}`);
