import assert from "node:assert/strict";
import { JSDOM } from "jsdom";

const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost/" });
Object.assign(globalThis, { window: dom.window, document: dom.window.document, navigator: dom.window.navigator, HTMLElement: dom.window.HTMLElement, Node: dom.window.Node, IS_REACT_ACT_ENVIRONMENT: true });
let fetches = 0;
let hold = false, aborted = 0;
globalThis.fetch = async (_url, init) => {
  fetches++;
  if (hold) return await new Promise<Response>((_, reject) => init?.signal?.addEventListener("abort", () => { aborted++; reject(init.signal!.reason); }, { once: true }));
  return new Response("missing", { status: 404 });
};
const React = await import("react");
const { render, act, waitFor, fireEvent, cleanup } = await import("@testing-library/react");
const root = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost";
const { WorldMeshAsset, WorldMeshLoadingContext, WorldMeshLoadingPane } = await import(`${root}/⏳️mesh-loading/🟦️.tsx`);
const { createWorldMeshLoading } = await import(`${root}/⏳️mesh-loading/🟦️.ts`);
const { WorldMeshHttpStatusError } = await import(`${root}/🌐️http-mesh-transfer/🟦️.ts`);
const loading = createWorldMeshLoading();
const jobs: Array<ReturnType<typeof Promise.withResolvers<unknown>>> = [];
const resets: string[] = [];
const open = () => { const job = Promise.withResolvers<unknown>(); jobs.push(job); return { ready: job.promise, release() {} }; };
const view = render(<WorldMeshLoadingContext.Provider value={loading}>
  <WorldMeshAsset url="mesh-a" resetCache={url => resets.push(url)} openSource={open}><span>loaded</span></WorldMeshAsset>
  <WorldMeshLoadingPane loading={loading} locale="en" />
</WorldMeshLoadingContext.Provider>);
assert.equal(view.queryByText("loaded"), null);
await act(async () => jobs[0]!.reject(new WorldMeshHttpStatusError(404)));
await waitFor(() => assert.ok(view.getByText("Mesh loading failed")));
fireEvent.click(view.getByRole("button", { name: "Retry mesh loading" }));
await waitFor(() => assert.equal(jobs.length, 2));
await act(async () => jobs[1]!.resolve(undefined));
await waitFor(() => assert.ok(view.getByText("loaded")));
assert.deepEqual(resets, ["mesh-a"]);
cleanup();
const { openWorldGlbSource, resetWorldGlbCache, retainWorldGlbSource } = await import(`${root}/🧩️glb-surface/🟦️.tsx`);
const failures: unknown[] = [];
const unhandled = (event: PromiseRejectionEvent) => failures.push(event.reason);
window.addEventListener("unhandledrejection", unhandled);
const status = createWorldMeshLoading();
const url = "http://localhost/one.glb";
const actual = render(<WorldMeshLoadingContext.Provider value={status}>
  {[0, 1].map(key => <WorldMeshAsset key={key} url={url} resetCache={resetWorldGlbCache} retainSource={retainWorldGlbSource} openSource={openWorldGlbSource}><span>loaded</span></WorldMeshAsset>)}
  <WorldMeshLoadingPane loading={status} locale="en" />
</WorldMeshLoadingContext.Provider>);
await waitFor(() => assert.ok(actual.getByText("Mesh loading failed")));
assert.equal(fetches, 1);
fireEvent.click(actual.getByRole("button", { name: "Retry mesh loading" }));
await waitFor(() => assert.equal(fetches, 2));
await waitFor(() => assert.ok(actual.getByText("Mesh loading failed")));
assert.deepEqual(failures, []);
cleanup();
hold = true;
const pendingUrl = "http://localhost/pending.glb";
const pending = render(<WorldMeshLoadingContext.Provider value={createWorldMeshLoading()}><WorldMeshAsset url={pendingUrl} resetCache={resetWorldGlbCache} retainSource={retainWorldGlbSource} openSource={openWorldGlbSource}><span>pending child</span></WorldMeshAsset></WorldMeshLoadingContext.Provider>);
await waitFor(() => assert.equal(fetches, 3));
pending.unmount();
await waitFor(() => assert.equal(aborted, 1));
hold = false;
const restoredStatus = createWorldMeshLoading();
const restored = render(<WorldMeshLoadingContext.Provider value={restoredStatus}><WorldMeshAsset url={pendingUrl} resetCache={resetWorldGlbCache} retainSource={retainWorldGlbSource} openSource={openWorldGlbSource}><span>restored child</span></WorldMeshAsset><WorldMeshLoadingPane loading={restoredStatus} locale="en" /></WorldMeshLoadingContext.Provider>);
await waitFor(() => assert.equal(fetches, 4));
await waitFor(() => assert.ok(restored.getByText("Mesh loading failed")));
assert.deepEqual(failures, []);
cleanup();
window.removeEventListener("unhandledrejection", unhandled);
console.log("HTTP refusal rendered and retried without mounting the failing child");
