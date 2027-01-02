import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-worker-terminal");
const output = join(generated, "bim-pane-refresh-lane-stage");
const parent = "e4f9d462fd64140c30a1645ea98c873b7257d9ac7287dd7c173fbdd19d83ba21";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const receipt = await readFile(join(base, "review.json"));
assert.equal(sha(receipt), parent);
type Row = { path: string; before: string; after: string; stage: string; source: string };
const review = JSON.parse(receipt.toString()) as { schema: string; changes: Row[] };
const changes: Row[] = [];
const objects = new Map<string, string>();

function replace(source: string, before: string, after: string) {
  assert.equal(source.split(before).length, 2, before);
  return source.replace(before, after);
}

async function edit(suffix: string, transform: (source: string) => string) {
  const match = review.changes.filter(row => row.path.endsWith(suffix));
  assert.equal(match.length, 1, suffix);
  const row = match[0]!;
  assert.equal(row.stage, "host");
  const source = await readFile(join(base, row.after), "utf8");
  assert.equal(sha(source), row.after);
  const next = transform(source);
  new Bun.Transpiler({ loader: "ts" }).transformSync(next);
  const after = sha(next);
  changes.push({ ...row, before: row.after, after });
  objects.set(after, next);
}

await edit("/🩹️ui-patch-reconciliation/🟦️.ts", source => {
  source = replace(source, "declare module", `/** 📮 Observes raw result provenance and the browser verdict inside one exact refresh turn. */
export type PaneRefreshPatchObserver = Readonly<{
  offer: (value: BrowserActorChildValue, offer: BrowserActorUiPatchOfferV1) => void;
  feedback: (offer: BrowserActorUiPatchOfferV1, result: BrowserActorUiPatchResultV1 & { readonly clientInstanceId: string }) => void;
  settled: (value: BrowserActorChildValue) => void;
}>;

declare module`);
  source = replace(source, "    receiveRespond?: (effect: BrowserActorChildValue) => boolean,\n  ): Promise<Readonly", "    receiveRespond?: (effect: BrowserActorChildValue) => boolean,\n    paneRefresh?: PaneRefreshPatchObserver,\n  ): Promise<Readonly");
  source = replace(source, '        if (captured === null) return { moreWork: browserActorRecord(browserActorTurnResult(value).status, "document browser actor: invalid render status").tag === "more-work", mutations };', `        if (captured === null) {
          const moreWork = browserActorRecord(browserActorTurnResult(value).status, "document browser actor: invalid render status").tag === "more-work";
          if (!moreWork) paneRefresh?.settled(value);
          return { moreWork, mutations };
        }`);
  source = replace(source, "        wipeBrowserActorValue(value);\n        value = null;\n        const renderMounts", "        paneRefresh?.offer(value, offer);\n        wipeBrowserActorValue(value);\n        value = null;\n        const renderMounts");
  source = replace(source, "        const windowVerdict = result.verdicts.find", "        paneRefresh?.feedback(offer, result);\n        const windowVerdict = result.verdicts.find");
  source = replace(source, "    observeIngress?: (ingress:unknown)=>void,\n  ): Promise<number>", "    observeIngress?: (ingress:unknown)=>void,\n    paneRefresh?: PaneRefreshPatchObserver,\n  ): Promise<number>");
  return replace(source, "this.reconcileUiPatches(owned, child, assertCurrent, publication, receiveReply, observeIngress);", "this.reconcileUiPatches(owned, child, assertCurrent, publication, receiveReply, observeIngress, undefined, paneRefresh);");
});

const surfaceReviewPath = "/🧷️actor-reservation/🖼️surface-rendering/🟦️.ts";
const surfacePreimage = "435ff1fb15443ba2154d5977e5dd0cea21050c7a5f1db655a77b0ba331d9c7e9";
const anchor = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(sha(anchor), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const actorFile = review.changes.find(row => row.path.endsWith("/🧷️actor-reservation/🟦️.ts"))!;
const surfacePath = actorFile.path.replace(/\/🧷️actor-reservation\/🟦️\.ts$/u, surfaceReviewPath);
assert.ok(!review.changes.some(row => row.path === surfacePath));
const surfaceSource = await readFile(join(JSON.parse(anchor.toString()).root, surfacePath), "utf8");
assert.equal(sha(surfaceSource), surfacePreimage);
let surface = replace(surfaceSource, 'import type { ReservationSession }', `import type { PaneRefreshPatchObserver } from "../🩹️ui-patch-reconciliation/🟦️.ts";
import type { ReservationSession }`);
surface = replace(surface, '        const viewState = windowViewContext(hostView, surface);\n        if (!viewState || !roster.some(window => window.id === surface && window.windowKindId === viewState.activeWindowKindId)) throw new Error("document browser actor: unknown host window instance");\n        return { tag: "surface-visible", val: { surface: { instance: lifetime.instanceId, surface }, bodyKey, viewState: encodePackValue(viewState) } };', `        const window = roster.find(window => window.id === surface);
        if (!window) throw new Error("document browser actor: unknown host window instance");
        return this.windowVisibleEvent(lifetime, hostView, window, bodyKey);`);
surface = replace(surface, '  /** 🗂️ Re-projects', `  private windowVisibleEvent(lifetime: ActorInstanceLifetime, hostView: ResolvedPluginViewState, window: BrowserActorWindowRosterV1["windows"][number], bodyKey: string): BrowserActorChildValue {
    const viewState = windowViewContext(hostView, window.id);
    if (!viewState || window.windowKindId !== viewState.activeWindowKindId) throw new Error("document browser actor: unknown host window instance");
    return { tag: "surface-visible", val: { surface: { instance: lifetime.instanceId, surface: window.id }, bodyKey, viewState: encodePackValue(viewState) } };
  }

  /** 🪟 Runs a verified, exact-pane post-lifecycle refresh through the ordinary turn lane. */
  refreshPaneAfterLifecycle(
    child: DocumentBrowserActorChild, windowId: string, windowKindId: string, assertMount: () => void,
    render: (window: BrowserActorChildValue, assertCurrent: () => void) => Promise<BrowserActorChildValue>,
    observer: PaneRefreshPatchObserver,
  ): Promise<void> {
    return this.hub.lanes.enqueueTurn(async () => {
      const session = this.session;
      const lifetime = session.lifetime;
      const hostView = session.renderedViewState;
      if (lifetime === null || hostView === null) throw new Error("document browser actor: pane refresh unavailable");
      const assertCurrent = () => {
        if (session.closed || session.abort.signal.aborted || session.child !== child || session.lifetime !== lifetime ||
            session.renderedViewState !== hostView || session.artifact.browserActorViewState !== hostView) {
          throw new Error("document browser actor: stale pane refresh");
        }
        assertMount();
      };
      assertCurrent();
      const roster = projectBrowserActorWindowRosterV1(hostView, session.windowKeys);
      const window = roster.find(window => window.id === windowId && window.windowKindId === windowKindId);
      const declared = session.lease.renderSurfaces();
      const surfaces = window && browserActorInstanceSurfacesV1(declared.windows, [window]);
      const target = surfaces && browserActorVisibleSurfacesV1({ ...declared, windows: surfaces }, "repaint")
        .find(surface => surface.context === "window" && surface.surface === windowId);
      if (!window || !target) throw new Error("document browser actor: pane is not in the live roster");
      const result = await render(this.windowVisibleEvent(lifetime, hostView, window, target.bodyKey), assertCurrent);
      try {
        assertCurrent();
        if (browserActorColdStatus(result).kind !== "idle") throw new Error("document browser actor: unexpected pane refresh ingress");
      } catch (error) {
        wipeBrowserActorValue(result);
        throw error;
      }
      const mutations = await this.hub.patches.driveTurnResult(result, child, assertCurrent, null, undefined, undefined, observer);
      assertCurrent();
      if (mutations !== 0) throw new Error("document browser actor: pane refresh mutated the document");
    });
  }

  /** 🗂️ Re-projects`);
new Bun.Transpiler({ loader: "ts" }).transformSync(surface);
const rendered = sha(surface);
changes.push({ path: surfacePath, before: surfacePreimage, after: rendered, source: "object", stage: "host" });
objects.set(rendered, surface);

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const bytes = JSON.stringify({ schema: review.schema, parent, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(bytes), parent, paths: changes.length }));
