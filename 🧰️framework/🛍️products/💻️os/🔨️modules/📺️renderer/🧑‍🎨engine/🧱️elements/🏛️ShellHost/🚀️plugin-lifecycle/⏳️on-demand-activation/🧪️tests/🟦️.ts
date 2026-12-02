import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { encodeStreamMuxFrameV1, decodeStreamMuxServerFrameV1 } from "@semio-tech/framework/io/stream-mux";
import { requestDevComponentV1, hostDemandCandidatesV1 } from "../🛣️dev-component/🟦️.ts";
import cases from "./🔣️.json";

test("component request uses the admitted route and propagates completion", async () => {
  for (const row of cases) {
    let close = 0;
    const progress: number[][] = [];
    const endpoint = { open(route: string, key: string, handlers: any) {
      expect(route).toBe("plugin-modules.activation"); expect(key).toBe("gis");
      queueMicrotask(() => { handlers.progress(2, 4, "work"); const encoded = encodeStreamMuxFrameV1({ kind: "end", stream: 1, reason: row.end as any, detail: "fixture" }); const frame = decodeStreamMuxServerFrameV1(encoded); if (!frame.ok || frame.frame.kind !== "end") throw Error("fixture"); handlers.end(frame.frame.reason, frame.frame.detail); });
      return { close: () => { close++; } };
    } };
    const pending = requestDevComponentV1(endpoint, "gis", new AbortController().signal, (done, total) => progress.push([done, total]));
    if (row.ok) await expect(pending).resolves.toBeUndefined(); else await expect(pending).rejects.toThrow();
    expect(progress).toEqual([[2, 4]]); expect(close).toBe(1);
  }
});

test("abort cancels and settles even when the stream sends no terminal frame", async () => {
  let close = 0; const abort = new AbortController();
  const pending = requestDevComponentV1({ open: () => ({ close: () => { close++; } }) }, "gis", abort.signal, () => {});
  abort.abort(); await expect(pending).rejects.toBeDefined(); expect(close).toBe(1);
});

test("fixture is independently validated and the host requests before installing", () => {
  const valid = new Ajv().compile({ type: "array", items: { type: "object", required: ["end", "ok"], additionalProperties: false, properties: { end: { enum: ["done", "failed", "refused", "cancelled"] }, ok: { type: "boolean" } } } });
  expect(valid(cases)).toBe(true);
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  expect(source).toContain("!import.meta.env.PROD && core.hostMode");
  expect(source.indexOf("await requestDevComponentV1(")).toBeLessThan(source.indexOf("await awaitDemandInstallV1("));
});

test("host registry entries with activation events remain demand candidates", () => {
  const rows = [{pluginId: "space", activationEvents: []}, {pluginId: "gis", activationEvents: ["on-artifact-kind:gis"]}];
  expect(hostDemandCandidatesV1(rows)).toEqual([rows[1]]);
});
