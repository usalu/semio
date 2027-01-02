import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import iconv from "iconv-lite";

const gen = new URL("./🗑️generated/", import.meta.url);
function frozen(name: string, pin: string, suffix: string): string {
  const dir = new URL(name + "/", gen);
  const bytes = readFileSync(new URL("review.json", dir));
  expect(Bun.SHA256.hash(bytes, "hex")).toBe(pin);
  const row = JSON.parse(bytes.toString()).changes.find((entry: { path: string }) => entry.path.endsWith(suffix));
  const content = readFileSync(new URL(row.after, dir));
  expect(Bun.SHA256.hash(content, "hex")).toBe(row.after);
  return content.toString();
}
const workerPin = "12b69307c7f759d3fa77d8ed4d1339a2ef4e0272aa24185883e6a2cae38ab696";
const worker = (name: string) => frozen("bim-pane-target-text-stage", workerPin, name);
const moduleUrl = (source: string) => "data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(source)).toString("base64");

test("pane target text agrees with native byte rules and preserves exact UTF-8 identity", async () => {
  const helper = moduleUrl(worker("/pane-wire-text.ts"));
  const { paneWireTarget } = await import(helper);
  const cases = [
    ["valid", "Wand 🧱", true],
    ["latin control allowed by native", "x\u0085", true],
    ["DEL", "x\x7f", false],
    ["NUL", "x\x00", false],
    ["separator", "x\x1f", false],
    ["newline", "x\n", false],
    ["ill-formed surrogate", "x\ud800", false],
    ["four-byte extent", "🧱".repeat(65), false],
  ] as const;
  const nativePin = "ae057f5c0b58bc56627b693d35f25041abe934fb72443ed34008a7c801f74eb0";
  const lift = frozen("bim-pane-disabled-boundary-native", nativePin, "/🎟️event-lift/🦀️.rs");
  expect(lift).toContain("value.bytes().any(|byte| byte < 32 || byte == 127)");
  expect(lift).toContain('pane_text(window, "bodyKey", MAX_PANE_BODY_KEY_BYTES)');
  const kernel = frozen("bim-pane-disabled-boundary-native", nativePin, "/pane-refresh-window.rs");
  expect(kernel).toContain("byte < 32 || byte == 127");
  for (const [label, value, accepted] of cases) {
    const bytes = iconv.encode(value, "utf8");
    const oracle = Boolean(bytes.length && bytes.length <= 256 && iconv.decode(bytes, "utf8") === value &&
      bytes.every(byte => byte >= 32 && byte !== 127));
    expect(oracle, label).toBe(accepted);
    expect(paneWireTarget(value, 256), label).toBe(accepted);
  }

  const lifecycle = worker("/pane-lifecycle.ts").replace('"./pane-wire-text.ts"', JSON.stringify(helper));
  const refresh = worker("/pane-refresh.ts").replace('"./pane-wire-text.ts"', JSON.stringify(helper));
  const { bindPaneLifecyclePoll } = await import(moduleUrl(lifecycle));
  const { createPaneRefreshEvent } = await import(moduleUrl(refresh));
  expect(lifecycle).toContain("const PANE_LIFECYCLE_POLL_ENABLED = false;");
  expect(refresh).toContain("const PANE_REFRESH_POLL_ENABLED = false;");
  const lifetime = { activationGeneration: 1n, instanceId: 3, guestLifetime: 1n };
  const party = { child: {}, scope: { spaceId: "space", documentId: "document" }, clientInstanceId: "client", activationGeneration: "1", instanceId: 3, lifetime };
  for (const [label, windowId, accepted] of cases) {
    const mount = { session: "s", sequence: 1, type: "mount", windowId, kind: "plan", incarnation: "k" };
    const prepareMount = () => bindPaneLifecyclePoll({ ...party, mount }, mount, {}, {}, () => {});
    const request = { lifetime, transitionSequence: 1n, paneEpoch: 1n, refreshId: 2n, windowId, windowKindId: mount.kind };
    const visual = (bodyKey: string) => ({ tag: "surface-visible", val: { surface: { instance: 3, surface: windowId }, bodyKey, viewState: new Uint8Array() } });
    const prepareRefresh = () => createPaneRefreshEvent(request, visual("body"), { ...party, mount, paneEpoch: 1n });
    if (accepted) {
      expect(prepareMount, label).not.toThrow();
      expect(prepareRefresh, label).not.toThrow();
      expect(() => createPaneRefreshEvent(request, visual("bad\x00"), { ...party, mount, paneEpoch: 1n }), label).toThrow("pane-refresh-owner-mismatch");
    } else {
      expect(prepareMount, label).toThrow("pane-lifecycle-invalid-owner");
      expect(prepareRefresh, label).toThrow("pane-refresh-owner-mismatch");
    }
  }
});
