import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const generated = new URL("./🗑️generated/", import.meta.url);
function frozen(name: string, pin: string, suffix: string): string {
  const dir = new URL(name + "/", generated);
  const bytes = readFileSync(new URL("review.json", dir));
  expect(Bun.SHA256.hash(bytes, "hex")).toBe(pin);
  const row = JSON.parse(bytes.toString()).changes.find((entry: { path: string }) => entry.path.endsWith(suffix));
  const content = readFileSync(new URL(row.after, dir));
  expect(Bun.SHA256.hash(content, "hex")).toBe(row.after);
  return content.toString();
}
const moduleUrl = (source: string) => "data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");

test("pane refresh snapshots exactly the bounded ordinary-buffer window", async () => {
  const text = moduleUrl(frozen("bim-pane-target-text-stage",
    "12b69307c7f759d3fa77d8ed4d1339a2ef4e0272aa24185883e6a2cae38ab696", "/pane-wire-text.ts"));
  const source = frozen("bim-pane-refresh-byte-snapshot-stage",
    "34485ce563779290226c08dbc2264575ed1bc7eb6bacfdbca30bf99a2f34e781", "/pane-refresh.ts");
  const { createPaneRefreshEvent } = await import(moduleUrl(source.replace('"./pane-wire-text.ts"', JSON.stringify(text))));
  expect(source).toContain("const PANE_REFRESH_POLL_ENABLED = false;");
  const lifetime = { activationGeneration: 1n, instanceId: 3, guestLifetime: 1n };
  const mount = { session: "s", sequence: 1, type: "mount", windowId: "plan", kind: "plan", incarnation: "k" };
  const owner = { activationGeneration: "1", instanceId: 3, lifetime, mount, paneEpoch: 1n };
  const request = { lifetime, transitionSequence: 1n, paneEpoch: 1n, refreshId: 2n, windowId: "plan", windowKindId: "plan" };
  const hold = (viewState: unknown) => createPaneRefreshEvent(request, { tag: "surface-visible", val: {
    surface: { instance: 3, surface: "plan" }, bodyKey: "body", viewState,
  } }, owner).val.window.viewState as Uint8Array;

  using db = new Database(":memory:");
  const slice = db.query("SELECT substr(?, ?, ?) AS bytes");
  for (const [source, start, extent, expected] of [
    [[9, 2, 3, 10], 1, 2, [2, 3]],
    [[0, 5, 6, 9], 0, 3, [0, 5, 6]],
    [[8, 2], 2, 0, []],
  ] as const) {
    const sourceBytes = Buffer.from(source);
    expect(slice.get(sourceBytes, start + 1, extent)).toEqual({ bytes: Uint8Array.from(expected) });
    const output = hold(sourceBytes.subarray(start, start + extent));
    sourceBytes.fill(254);
    expect([...output]).toEqual(expected);
    expect(Buffer.isBuffer(output)).toBe(false);
  }

  class OverriddenView extends Uint8Array {
    override get byteLength() { return 0; }
    override slice(): Uint8Array { throw Error("overridden slice"); }
  }
  expect([...hold(new OverriddenView([1, 2]))]).toEqual([1, 2]);
  expect(() => hold(new OverriddenView(4_000_000))).toThrow("pane-refresh-owner-mismatch");
  expect(() => hold(new Uint8Array(new SharedArrayBuffer(2)))).toThrow("pane-refresh-owner-mismatch");
  const buffer = new ArrayBuffer(8);
  const detached = new Uint8Array(buffer);
  structuredClone(buffer, { transfer: [buffer] });
  expect(buffer.byteLength).toBe(0);
  expect(() => hold(detached)).toThrow("pane-refresh-owner-mismatch");
  expect(() => hold(new DataView(new ArrayBuffer(2)))).toThrow("pane-refresh-owner-mismatch");
});
