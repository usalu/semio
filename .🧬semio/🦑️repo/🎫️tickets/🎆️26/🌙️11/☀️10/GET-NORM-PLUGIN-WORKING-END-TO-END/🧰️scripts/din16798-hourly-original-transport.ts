import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const transport = resolve(renderer, "🔌️PluginRuntime/🚚️handle-turn-drive");
const { captureOriginalTextDraftV1, claimOriginalTextDraftV1 } = await import(resolve(transport, "original-text-draft.ts"));
const { ORIGINAL_MEDIA_PAGE_BYTES, sendOriginalMedia } = await import(resolve(transport, "original-media-sender.ts"));

const norm = "✏️s/🔌️plugins/📕️norm";
const artifact = `${norm}/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any`;
const read = (file: string) => readFileSync(file, "utf8");
const fixture = JSON.parse(read(`${artifact}/🧬️schema/🧬️mutations/🧪️tests/🧫️hourly-comfort/🔣️.json`));
const max = JSON.parse(read("🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🧪️tests/🧫️fixtures/📄️pages/🔣️.json")).commandMaximumBytes;
const issuer = read(`${artifact}/✏️editor/hourly-source-issuer.rs`);
const action = issuer.match(/pub const TOOL: &str = "([^"]+)"/u)?.[1];
assert.ok(action);
const editor = read(`${artifact}/✏️editor/🦀️.rs`);
assert.match(editor, /with_hourly_comfort_draft\(tree,[^\n]+crate::hourly_source_issuer::TOOL\)/u);
const props = read(`${norm}/📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧾️properties/🦀️.rs`);
const draft = props.slice(props.indexOf("pub fn with_hourly_comfort_draft"), props.indexOf("fn hourly_comfort_summary"));
assert.match(draft, /action_id: action_id.into\(\)/u);
assert.doesNotMatch(draft, /action_id: "setField"/u);
assert.ok(read(`${renderer}/✏️TextEditor/🟦️.tsx`).includes(`explicitDraft.editAction === "${action}"`));

const controllerId = "s.norm.din16798@1/*#editor";
const identity = { pluginId: "norm", appId: "din16798", sessionInstanceId: 7, runtimeKey: "runtime", clientInstanceId: "test-client" };
const documentId = "hourly-witness";
const path = "zones[id=zone-office].hourlyComfort";
const digest = createHash("sha256").update(path).digest("hex");
const revision = "42";
const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: identity.sessionInstanceId, documentId, baseRevision: "000000000000002a" + "0".repeat(48) };
const origin = { ...identity, controllerId, document: { runtimeKey: identity.runtimeKey, clientInstanceId: identity.clientInstanceId, scope: { documentId, spaceId: "norm-test" } } };
const request = { loan, kind: 1, maximumFileBytes: max, source: { kind: "text-draft", publicationRevision: revision, destinationDigest: digest } };
const cases = fixture.cases.filter((row: { id: string }) => row.id === "complete" || row.id === "missing-hour");
assert.equal(cases.length, 2);

for (const testcase of [...cases, { ...cases[0], id: "cancelled" }]) {
  const text = JSON.stringify({ ...fixture.evidence, samples: Array.from({ length: testcase.hours }, () => fixture.sample) }, null, 2);
  assert.ok(Buffer.byteLength(text) > 524288);
  let onRetire: () => void = () => {};
  const owner = { active: true, identity, subscribeRetirement(listener: () => void) { onRetire = listener; return () => {}; } };
  const capture = captureOriginalTextDraftV1({ owner, controllerId, scope: "mounted-draft", token: {}, path, revision, text, current: () => owner.active });
  try {
    assert.equal(capture.bind({ operationId: "1", generation: "2" }), true);
    assert.equal(await claimOriginalTextDraftV1({ ...request, source: { ...request.source, publicationRevision: "43" } }, origin), undefined);
    const claimed = await claimOriginalTextDraftV1(request, origin);
    assert.ok(claimed?.current());
    assert.equal(await claimOriginalTextDraftV1(request, origin), undefined);
    const streamed = createHash("sha256");
    const abort = new AbortController();
    const frames: string[] = [];
    let pages = 0;
    let bytes = 0;
    const run = sendOriginalMedia(loan, claimed.source, max, async (frame: any, body?: Uint8Array) => {
      frames.push(frame.kind);
      if (frame.kind === "begin") assert.equal(frame.byteLength, Buffer.byteLength(text));
      if (frame.kind !== "page") return;
      assert.equal(frame.index, pages++);
      assert.ok(body && body.length === frame.byteLength && body.length <= ORIGINAL_MEDIA_PAGE_BYTES);
      bytes += body.length;
      streamed.update(body);
      if (testcase.id === "cancelled") abort.abort(new Error("witness cancellation"));
    }, { signal: abort.signal, current: claimed.current, progress(completed: number, total: number) {
      assert.equal(completed, bytes);
      assert.equal(total, Buffer.byteLength(text));
    } });
    if (testcase.id === "cancelled") {
      await assert.rejects(run, /witness cancellation/u);
      assert.deepEqual(frames, ["begin", "page", "cancel"]);
    } else {
      await run;
      assert.equal(frames.at(-1), "complete");
      assert.equal(bytes, Buffer.byteLength(text));
      assert.equal(streamed.digest("hex"), createHash("sha256").update(text).digest("hex"));
      assert.equal(JSON.parse(text).samples.length === 8760, testcase.accepted);
    }
    owner.active = false;
    onRetire();
    assert.equal(claimed.current(), false);
    console.log(testcase.id, pages, "pages", bytes, "bytes", frames.at(-1));
  } finally { capture.close(); }
}
