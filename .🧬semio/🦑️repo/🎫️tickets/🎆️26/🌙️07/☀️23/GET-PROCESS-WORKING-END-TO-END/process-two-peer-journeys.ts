/** 🤝️ The `concurrent` two-human journey of the Process editor: both authors submit an Add Step at the same moment and every peer converges on the same ordered timeline holding both new steps, with the Hub frontier advancing by both edits.
 *
 * Loaded through `verify two-human --journey concurrent --edit-witness-module <this file>`: the runner imports the witness module before it checks the journey name, so importing this module registers the journey in the framework's own `JOURNEYS` table without touching the framework. The framework witness stages do not apply (no framework stage models two simultaneous edits), so `createEditWitness` yields none and the journey records its own typed checks.
 *
 * @see ./process-two-peer.json - the language-neutral scenario matrix this journey belongs to.
 * @see ✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts - the typed step reader and the concurrent transition law.
 */
import { JOURNEYS } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🟦️.ts";
import { waitForHubAdvanceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🗄️head.ts";
import { edit, hubHead } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🏠️space-creation-and-edits/🟦️.ts";
import { openedUiOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔒️adapter/🟦️.ts";
import { processConcurrentTransitionV1, readProcessSteps } from "../../../../../../../✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts";

type Run = (typeof JOURNEYS)["edit"]["run"];
type Context = Parameters<Run>[0];
type Steps = Awaited<ReturnType<typeof readProcessSteps>>;

export const CONCURRENT_REQUIRED = ["A creates + opens", "B opens via Space index", "presence 2/2", "every window accepts interaction", "Both start from an empty timeline", "Both author at once", "Concurrent edits converge", "Hub commits both edits"] as const;
export const CONCURRENT_WINDOW_MS = 3000;

/** 👀️ Reads both peers' typed timelines in one round, each through its own Artifact and Inspection panels. */
async function readBoth(context: Context): Promise<{ a: Steps; b: Steps }> {
  const { A, B, options } = context, signal = options.signal;
  const [ownerA, ownerB] = [openedUiOwnerV1(A.page, signal), openedUiOwnerV1(B.page, signal)];
  try {
    const [a, b] = await Promise.all([readProcessSteps(ownerA.ui as never, signal, options.locale), readProcessSteps(ownerB.ui as never, signal, options.locale)]);
    return { a, b };
  } finally {
    await Promise.all([ownerA.finish(), ownerB.finish()]);
  }
}

/** ⏳️ Polls until `accept` holds on a fresh read, or the budget ends; answers the last read either way. */
async function settle(context: Context, accept: (read: { a: Steps; b: Steps }) => boolean, budgetMs: number): Promise<{ ok: boolean; read: { a: Steps; b: Steps } | undefined; error?: string }> {
  const deadline = Date.now() + budgetMs;
  let read: { a: Steps; b: Steps } | undefined, error: string | undefined;
  while (Date.now() < deadline) {
    context.options.signal.throwIfAborted();
    try {
      read = await readBoth(context);
      if (accept(read)) return { ok: true, read };
    } catch (failure) {
      error = String(failure);
    }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  return { ok: false, read, error };
}

/** 🤝️ Both authors add a step at the same time. */
async function concurrentJourney(context: Context): Promise<void> {
  const { A, B, check, plugin, pins, options, artifactId } = context;
  if (plugin !== "process") throw Error("The concurrent journey drives the Process editor");
  if (pins.pluginVerbs[plugin] !== "addStep") throw Error("The concurrent journey requires the pinned addStep command");
  const start = await settle(context, ({ a, b }) => a.length === 0 && b.length === 0, 30_000);
  check("Both start from an empty timeline", start.ok, { artifactId, locale: options.locale, error: start.error });
  if (!start.ok) throw Error("The peers did not start from the same empty timeline");
  const head0 = await hubHead(options.hub, options.adminCapabilityFile, artifactId);
  if (typeof head0 !== "number") throw Error("The concurrent journey requires an authoritative Hub head (--admin-capability)");
  const [first, second] = await Promise.all([edit(A, plugin, pins), edit(B, plugin, pins)]);
  const gapMs = Math.abs(first.submittedAt - second.submittedAt);
  check("Both author at once", first.applied && second.applied && gapMs <= CONCURRENT_WINDOW_MS, { artifactId, verb: first.verb, submittedGapMs: gapMs, windowMs: CONCURRENT_WINDOW_MS });
  const converged = await settle(context, ({ a, b }) => processConcurrentTransitionV1([], a, b), 60_000);
  check("Concurrent edits converge", converged.ok, { artifactId, locale: options.locale, before: [], a: converged.read?.a ?? [], b: converged.read?.b ?? [], error: converged.error });
  let head1: number | string | null = head0;
  for (let attempt = 0; attempt < 20 && !(typeof head1 === "number" && head1 >= head0 + 2); attempt++) {
    head1 = (await waitForHubAdvanceV1(() => hubHead(options.hub, options.adminCapabilityFile, artifactId), typeof head1 === "number" ? head1 : head0, options.signal, 8, 250)) ?? head1;
  }
  check("Hub commits both edits", typeof head1 === "number" && head1 >= head0 + 2, { artifactId, hubHead: [head0, head1] });
}

(JOURNEYS as Record<string, unknown>)["concurrent"] = { run: concurrentJourney, seed: "hub", shareRole: /author|autor/iu, memberRole: "author", checks: CONCURRENT_REQUIRED.length, check: "two-human", required: CONCURRENT_REQUIRED };

/** 🔌️ The runner asks every witness module for `createEditWitness`; the concurrent journey needs no framework witness. */
export const createEditWitness = (): undefined => undefined;
