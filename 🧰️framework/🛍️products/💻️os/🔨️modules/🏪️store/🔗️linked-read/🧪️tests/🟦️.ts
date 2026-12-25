/** 🔗️ Third-party check of the shared linked-read transcripts: Ajv validates them and an independent model reproduces every outcome. */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { Buffer } from "node:buffer";
import Ajv from "ajv";

const load = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fixture = load("../🧫️fixtures/🔣️.json");
const validate = new Ajv({ strict: false }).compile(load("../🧬️schema/🔣️.json"));
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const shared = "../../👷️worker/🧷️actor-reservation/🔗️linked-read/🪟️closed-target/";
const { refusals, maximumActors: browserActors } = load(`${shared}🔣️.json`);
for (const text of Object.values<Record<string, string>>(refusals)) assert.ok(text.en && text.de);

const { pageBytes, maximumBytes, maximumPending, maximumActors } = fixture.limits;
assert.equal(maximumActors, browserActors);
for (const law of fixture.cases) {
  const store = new Map<string, any>(Object.entries(law.store));
  const deleted = new Set<string>();
  let queue: any[] = [];
  const completions: any[] = [];
  const count = { opens: 0, closes: 0, reads: 0 };
  const refuse = (reader: string, code: string) => completions.push({ reader, refusal: `link-read.${code}` });
  const close = (open: any) => { if (open.document) count.closes++; };
  const drop = (gone: (waiter: any) => boolean) => {
    queue = queue.filter((open) => {
      open.waiters = open.waiters.filter((waiter: any) => !gone(waiter));
      if (open.waiters.length === 0) close(open);
      return open.waiters.length > 0;
    });
  };
  const step = () => {
    const open = queue.shift();
    if (!open) return;
    const fail = (code: string) => { for (const waiter of open.waiters) refuse(waiter.reader, code); close(open); };
    if (!open.document) {
      const document = store.get(open.artifact);
      open.document = open.head;
      open.chunks = [];
      open.length = 0;
      count.opens++;
      if (open.document.bytes.length > maximumBytes) return fail("target-unavailable");
    } else {
      const chunk = Buffer.from(open.document.bytes).subarray(open.length, open.length + pageBytes);
      open.chunks.push(chunk);
      open.length += chunk.length;
      count.reads++;
    }
    if (open.length < open.document.bytes.length) return queue.push(open);
    for (const waiter of open.waiters) completions.push({ reader: waiter.reader, bytes: [...Buffer.concat(open.chunks)] });
    close(open);
  };
  for (const action of law.steps) {
    if (action.request) {
      const { reader, owner, artifact, pin, dialect } = action.request;
      if (queue.flatMap((open) => open.waiters).filter((waiter) => waiter.owner === owner).length >= maximumPending) { refuse(reader, "capacity"); continue; }
      const head = store.get(artifact);
      if (!head) { refuse(reader, deleted.has(artifact) ? "target-deleted" : "target-unavailable"); continue; }
      if (JSON.stringify(head.dialect) !== JSON.stringify(dialect)) { refuse(reader, "target-dialect"); continue; }
      const key = JSON.stringify([artifact, head.revision, pin, dialect]);
      let open = queue.find((candidate) => candidate.key === key);
      if (!open) {
        if (queue.length >= maximumActors) { refuse(reader, "capacity"); continue; }
        queue.push((open = { key, head, waiters: [] }));
      }
      open.waiters.push({ reader, owner });
    } else if (action.step) for (let turn = 0; turn < action.step; turn++) step();
    else if (action.run) while (queue.length) step();
    else if (action.cancel) {
      if (queue.some((open) => open.waiters.some((waiter: any) => waiter.reader === action.cancel))) refuse(action.cancel, "cancelled");
      drop((waiter) => waiter.reader === action.cancel);
    } else if (action.retire !== undefined) drop((waiter) => waiter.owner === action.retire);
    else if (action.delete) { store.delete(action.delete); deleted.add(action.delete); }
    else store.set(action.write.artifact, action.write.document);
  }
  assert.deepEqual({ completions, ...count }, law.expect, law.name);
}
console.log(`linked-read: ${fixture.cases.length} transcripts`);
