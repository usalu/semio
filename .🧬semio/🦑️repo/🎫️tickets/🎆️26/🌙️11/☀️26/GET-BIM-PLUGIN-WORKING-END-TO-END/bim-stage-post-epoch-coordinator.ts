import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-post-epoch");
const output = join(generated, "bim-post-epoch-coordinator-reviewed-stage");
const parent = "ae7795de52f2901e9473957d7ee3af175ba9da72b0413dc8c83ab3696bb0895d";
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
  source = replace(source, "/** 📮 Observes raw result provenance", `export type WorkerUiPatchResult = BrowserActorUiPatchResultV1 & Readonly<{ clientInstanceId: string }>;

/** 📮 Observes raw result provenance`);
  source = replace(source, "result: BrowserActorUiPatchResultV1 & { readonly clientInstanceId: string }", "result: WorkerUiPatchResult");
  source = replace(source, "): Promise<BrowserActorUiPatchResultV1> {", "): Promise<WorkerUiPatchResult> {");
  source = replace(source, "let resolve!: (result: BrowserActorUiPatchResultV1)", "let resolve!: (result: WorkerUiPatchResult)");
  source = replace(source, "new Promise<BrowserActorUiPatchResultV1>", "new Promise<WorkerUiPatchResult>");
  return replace(source, "  settleUiPatch(result: BrowserActorUiPatchResultV1): void {", "  settleUiPatch(result: WorkerUiPatchResult): void {");
});

await edit("/🧷️actor-reservation/🗃️state/🟦️.ts", source => replace(
  replace(source, 'import type { BrowserActorUiPatchOfferV1, BrowserActorUiPatchResultV1 } from "@semio-tech/framework/browser-bundle/patch-handoff";',
    'import type { BrowserActorUiPatchOfferV1 } from "@semio-tech/framework/browser-bundle/patch-handoff";\nimport type { WorkerUiPatchResult } from "../🩹️ui-patch-reconciliation/🟦️.ts";'),
  "readonly resolve: (result: BrowserActorUiPatchResultV1) => void", "readonly resolve: (result: WorkerUiPatchResult) => void"));

await edit("/🧷️actor-reservation/🟦️.ts", source => {
  assert.equal((source.match(/\bBrowserActorUiPatchResultV1\b/gu) ?? []).length, 2);
  source = source.replace(/import type \{ BrowserActorUiPatchResultV1 \} from "[^"]+";/u,
    'import type { WorkerUiPatchResult } from "./🩹️ui-patch-reconciliation/🟦️.ts";');
  return replace(source, "  settleUiPatch(result: BrowserActorUiPatchResultV1): void", "  settleUiPatch(result: WorkerUiPatchResult): void");
});

await edit("/🖼️surface-rendering/🟦️.ts", source => {
  source = replace(source, 'import type { PaneRefreshPatchObserver }', `import { MOUNT_AUTHORITY_ENABLED } from "../../mount-authority-policy.ts";
import { PostEpochPaintLedger, type PostEpochFreshRender, type PostEpochPaintOwner } from "../🗃️state/post-epoch-paint.ts";
import type { MountPaintChallengeV1 } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";
import type { PaneRefreshPatchObserver }`);
  source = replace(source, "  private readonly hub: ReservationHub;", "  private readonly hub: ReservationHub;\n  private postEpoch: { child: DocumentBrowserActorChild; ledger: PostEpochPaintLedger } | null = null;\n  private readonly activeRefreshes = new WeakSet<object>();");
  source = replace(source, "  refreshPaneAfterLifecycle(\n", "  refreshPaneAfterLifecycle<Result>(\n");
  source = replace(source, "    observer: PaneRefreshPatchObserver,\n  ): Promise<void> {", "    observer: PaneRefreshPatchObserver, complete: () => Result,\n  ): Promise<Result> {");
  source = replace(source, '      if (mutations !== 0) throw new Error("document browser actor: pane refresh mutated the document");\n    });',
    '      if (mutations !== 0) throw new Error("document browser actor: pane refresh mutated the document");\n      return complete();\n    });');
  return replace(source, "  /** 🗂️ Re-projects", `  /** 🖼️ Converts the settled scheduler refresh and exact browser verdict into a presentation challenge. */
  async refreshPostEpochPaint(
    child: DocumentBrowserActorChild, token: object, owner: PostEpochPaintOwner,
    render: (window: BrowserActorChildValue, assertCurrent: () => void) => Promise<BrowserActorChildValue>,
    readFresh: (terminal: BrowserActorChildValue) => PostEpochFreshRender | null,
  ): Promise<MountPaintChallengeV1 | null> {
    if (!MOUNT_AUTHORITY_ENABLED || !token || typeof token !== "object" ||
        this.activeRefreshes.has(token) || !this.ownsPostEpoch(child, owner)) return null;
    if (this.postEpoch?.child !== child) {
      this.postEpoch?.ledger.close();
      this.postEpoch = { child, ledger: new PostEpochPaintLedger(child, (current, captured) =>
        current === child && this.ownsPostEpoch(child, captured)) };
    }
    const { ledger } = this.postEpoch;
    if (!ledger.begin(child, token, owner)) return null;
    this.activeRefreshes.add(token);
    let outcome: PostEpochFreshRender | null = null;
    try {
      return await this.refreshPaneAfterLifecycle(child, owner.mount.windowId, owner.mount.kind, () => {
        if (!this.ownsPostEpoch(child, owner)) throw new Error("document browser actor: stale pane refresh epoch");
      }, render, {
        offer: (_, offer) => { ledger.offer(child, token, offer); },
        feedback: (_, result) => { ledger.acknowledge(child, token, result); },
        settled: terminal => { outcome = readFresh(terminal); },
      }, () => {
        const binding = outcome && ledger.commit(child, token, outcome);
        return binding ? this.session.offerFirstPaint(binding) : null;
      });
    } finally {
      ledger.discard(child, token);
      this.activeRefreshes.delete(token);
    }
  }

  private ownsPostEpoch(child: DocumentBrowserActorChild, owner: PostEpochPaintOwner): boolean {
    const session = this.session;
    const lifetime = session.lifetime;
    const mount = session.mountPaintReceiver()?.current(owner.mount.windowId);
    return session.child === child && !!lifetime && !!mount && owner.paneEpoch === BigInt(mount.sequence) &&
      lifetime.activationGeneration === owner.lifetime.activationGeneration && lifetime.instanceId === owner.instanceId &&
      lifetime.guestLifetime === owner.lifetime.guestLifetime && session.generation.toString() === owner.activationGeneration &&
      session.artifact.openClientInstanceId === owner.clientInstanceId && session.lease.fields().surface.surfaceId === owner.verifiedSurfaceId &&
      session.scope.spaceId === owner.scope.spaceId && session.scope.documentId === owner.scope.documentId &&
      mount.session === owner.mount.session && mount.sequence === owner.mount.sequence && mount.type === owner.mount.type &&
      mount.kind === owner.mount.kind && mount.windowId === owner.mount.windowId && mount.incarnation === owner.mount.incarnation;
  }

  /** 🗂️ Re-projects`);
});

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const bytes = JSON.stringify({ schema: review.schema, parent, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(bytes), parent, paths: changes.length }));
