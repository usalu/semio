import { afterAll, beforeAll, expect, test } from "bun:test";
import { resolve } from "node:path";
import fixtures from "./ifc-earlier-measurement-context-cases.json";
import { contextualIfc } from "./ifc-earlier-measurement-context-fixtures.ts";

const proto = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
type Message = {
  kind: string; message?: string; state: { revision: string };
  preview: { metresPerUnit?: number; meshes: unknown[] }; file: Blob;
};
let worker: Worker;
beforeAll(() => {
  const source = resolve(process.env.IFC_EDITION_WORKER_SOURCE ?? proto + "/edition-worker.ts");
  worker = new Worker(source, { smol: true });
});
afterAll(() => worker?.terminate());
function send(data: Record<string, unknown>, expected: string): Promise<Message> {
  return new Promise((resolveMessage, reject) => {
    const cleanup = () => {
      worker.removeEventListener("message", receive);
      worker.removeEventListener("error", failure);
    };
    const failure = (event: ErrorEvent) => { cleanup(); reject(event.error ?? Error(event.message)); };
    const receive = (event: MessageEvent<Message>) => {
      const result = event.data;
      if (result.kind === "progress") return;
      cleanup();
      if (result.kind === expected) resolveMessage(result);
      else reject(Error(`expected ${expected}: ${result.message ?? result.kind}`));
    };
    worker.addEventListener("message", receive);
    worker.addEventListener("error", failure);
    worker.postMessage(data);
  });
}
for (const edition of fixtures.editions) for (const variant of fixtures.cases) {
  test(edition.edition + " " + variant.id, async () => {
    const source = contextualIfc(edition, variant.id);
    const request = { kind: "open", edition: edition.edition, source: new Blob([source]), preview: true, replay: [] };
    if (variant.id === "missing-root") {
      const refused = await send(request, "error");
      expect(refused.message).toMatch(/references missing #9102/u);
      return;
    }
    const opened = await send(request, "opened");
    if (variant.permitted) {
      expect(opened.preview.metresPerUnit).toBe(edition.expectedMetres);
      expect(opened.preview.meshes.length).toBeGreaterThan(0);
    } else {
      expect(opened.preview.metresPerUnit).toBeUndefined();
    }
    const exported = await send({ kind: "export", revision: opened.state.revision }, "exported");
    expect(await exported.file.text()).toEqual(source);
  });
}
