/** 🤝️ Two authors concurrently process distinct outputs of one shared split.
 * @see ./process-two-peer.json
 */
import cutContract from "./cut-contract.json";
import { JOURNEYS } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🟦️.ts";
import { waitForHubAdvanceV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🗄️head.ts";
import { docText, hubHead } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🏠️space-creation-and-edits/🟦️.ts";
import { openedUiOwnerV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔒️adapter/🟦️.ts";
import { short } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🔑️sessions/🟦️.ts";
import { clickVerbRow, fillStagedArgument, submitStagedVerb } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import { createReconnectWitness, readProcessSteps } from "../../../../../✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts";

import { branchConvergenceV1, reconnectInputV1, splitBaselineV1, type Edge } from "./process-two-peer-law.ts";

type Run = (typeof JOURNEYS)["edit"]["run"];
type Context = Parameters<Run>[0];
type Session = Context["A"];
type Steps = Awaited<ReturnType<typeof readProcessSteps>>;
const tree = '[data-tree-window-key="process3d-play-document.tree"]';
const artifact = '[id="framework.panel.artifact"]';
export const CONCURRENT_REQUIRED = ["A creates + opens", "B opens via Space index", "presence 2/2", "every window accepts interaction", "Both share a split baseline", "Both author at once", "Concurrent edits converge", "Hub commits both edits"] as const;
export const CONCURRENT_WINDOW_MS = 3000;

/** 🌳️ Reads visible row identities and their nearest tree parent after the witness has expanded the tree. */
async function treeEdges(session: Session): Promise<Edge[]> {
  await session.page.locator(artifact).first().click();
  return session.page.locator(`${tree} [role="treeitem"][id]`).evaluateAll((nodes) => {
    const stack: { id: string; level: number }[] = [], edges: { id: string; parent: string | null }[] = [];
    for (const node of nodes) {
      if (!node.getClientRects().length) continue;
      const level = Number(node.getAttribute("aria-level")), id = node.id;
      if (!id || !Number.isInteger(level) || level < 1) throw Error("A tree row has no valid identity or level");
      while (stack.length && stack[stack.length - 1]!.level >= level) stack.pop();
      edges.push({ id, parent: stack.at(-1)?.id ?? null });
      stack.push({ id, level });
    }
    return edges;
  });
}

/** 👀️ Reads both independent typed timelines and their actual tree parentage. */
async function readBoth(context: Context): Promise<{ a: Steps; b: Steps; treeA: Edge[]; treeB: Edge[] }> {
  const { A, B, options } = context, signal = options.signal;
  const [ownerA, ownerB] = [openedUiOwnerV1(A.page, signal), openedUiOwnerV1(B.page, signal)];
  try {
    const [a, b] = await Promise.all([readProcessSteps(ownerA.ui as never, signal, options.locale), readProcessSteps(ownerB.ui as never, signal, options.locale)]);
    const [treeA, treeB] = await Promise.all([treeEdges(A), treeEdges(B)]);
    return { a, b, treeA, treeB };
  } finally {
    await Promise.all([ownerA.finish(), ownerB.finish()]);
  }
}

type Read = Awaited<ReturnType<typeof readBoth>>;
/** ⏳️ Polls the actual peer projections until they satisfy a condition. */
export async function settle(context: Context, accept: (read: Read) => boolean, budgetMs: number): Promise<{ ok: boolean; read?: Read; error?: string }> {
  const deadline = Date.now() + budgetMs;
  let read: Read | undefined, error: string | undefined;
  while (Date.now() < deadline) {
    context.options.signal.throwIfAborted();
    try { read = await readBoth(context); if (accept(read)) return { ok: true, read }; } catch (failure) { error = String(failure); }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  return { ok: false, read, error };
}

/** 🎛️ Stages a public command, refusing absent or substituted arguments. */
async function stage(session: Session, verb: string, args: Readonly<Record<string, string>>, liveId: string): Promise<void> {
  const execute = session.page.locator(`[id$=".action.${verb}.execute"]:visible, [id^="command-"][id$=".${verb}-execute"]:visible`).first();
  if (!(await execute.isVisible().catch(() => false))) {
    const opened = await clickVerbRow(session.page, verb, true);
    if (opened !== "ok") throw Error(`${verb} did not open: ${opened}`);
  }
  await execute.waitFor({ state: "visible", timeout: 20_000 });
  for (const [key, value] of Object.entries(args)) {
    const result = await fillStagedArgument(session.page, key, value, liveId);
    if (result !== `${key}=${value}`) throw Error(`${verb} argument ${key} was not staged exactly: ${result}`);
  }
}

/** 📍️ Stages a saw cut with an explicit world position. */
export async function stageCut(session: Session, station: number, liveId: string): Promise<void> {
  await stage(session, "addStep", { machineId: cutContract.machineId, capabilityId: cutContract.capabilityId }, liveId);
  const vector = session.page.locator('[data-staged-control="vector"][id$=".arg.position"]').first();
  for (const [index, axis] of ["x", "y", "z"].entries()) {
    const input = vector.locator(`input[id$=".${axis}"]`);
    const value = [station, 0, cutContract.cutZ][index]!;
    await input.fill(String(value));
    await input.blur();
    if (Number(await input.inputValue()) !== value) throw Error(`Add Step position ${axis} was not staged exactly`);
  }
}

/** 🎯️ Selects the exact mounted piece and waits for the shared selection state. */
export async function selectPiece(session: Session, id: string): Promise<void> {
  await session.page.locator(artifact).first().click();
  const row = session.page.locator(`${tree} [role="treeitem"][id=${JSON.stringify(id)}]`).first();
  await row.click();
  await session.page.waitForFunction((selector) => document.querySelector(selector)?.getAttribute("aria-selected") === "true", `${tree} [role="treeitem"][id=${JSON.stringify(id)}]`, { timeout: 15_000 });
}

/** 🪵️ Loads the public example, preserves its installed workshop and converges on an empty timber stock. */
export async function freshTimber(context: Context): Promise<string> {
  const { A, pins } = context;
  await stage(A, "setActiveExample", { exampleId: "demo" }, pins.liveId);
  if (await submitStagedVerb(A.page, "setActiveExample") !== "ok") throw Error("Could not load the timber example");
  const demo = await settle(context, ({ treeA, treeB }) => ["crosscut", "lap-joint-cut", "dowel-drill", "dowel-attach"].every((id) => treeA.some((edge) => edge.id === id)) && JSON.stringify(treeA) === JSON.stringify(treeB), 180_000);
  if (!demo.ok) throw Error(`The shared timber example did not settle: ${demo.error ?? "different peer timelines"}`);
  await stage(A, "setStock", { kind: "box", material: "timber" }, pins.liveId);
  if (await submitStagedVerb(A.page, "setStock") !== "ok") throw Error("Could not reset the timber stock");
  const empty = await settle(context, ({ a, b, treeA, treeB }) => a.length === 0 && b.length === 0 && treeA.length === 1 && JSON.stringify(treeA) === JSON.stringify(treeB), 180_000);
  if (!empty.ok || !empty.read) throw Error(`The shared stock did not settle: ${empty.error ?? "different peer trees"}`);
  const stock = empty.read.treeA[0]!.id;
  return stock;
}

/** 🤝️ Makes a shared split, then commits one simultaneous cut on each output. */
async function concurrentJourney(context: Context): Promise<void> {
  const { A, B, check, plugin, pins, options, artifactId } = context;
  if (plugin !== "process" || pins.pluginVerbs[plugin] !== "addStep") throw Error("The concurrent journey requires Process Add Step");
  const stock = await freshTimber(context);
  await selectPiece(A, stock);
  await stageCut(A, 0, pins.liveId);
  if (await submitStagedVerb(A.page, "addStep") !== "ok") throw Error("Could not submit the baseline cut");
  const baseline = await settle(context, splitBaselineV1, 180_000);
  const seed = baseline.read?.a[0]?.id, pieces = seed ? [`${seed}#0`, `${seed}#1`] : [];
  check("Both share a split baseline", baseline.ok, { artifactId, locale: options.locale, before: baseline.read?.a ?? [], pieces, treeA: baseline.read?.treeA ?? [], treeB: baseline.read?.treeB ?? [], error: baseline.error });
  if (!baseline.ok || !baseline.read || pieces.length !== 2) throw Error("The peers did not share two actual split pieces");
  const before = baseline.read.a, head0 = await hubHead(options.hub, options.adminCapabilityFile, artifactId);
  if (typeof head0 !== "number") throw Error("The concurrent journey requires an authoritative Hub head (--admin-capability)");
  await Promise.all([selectPiece(A, pieces[0]!), selectPiece(B, pieces[1]!)]);
  await Promise.all([stageCut(A, -0.09, pins.liveId), stageCut(B, 0.09, pins.liveId)]);
  const submit = async (session: Session) => { const submittedAt = Date.now(); const result = await submitStagedVerb(session.page, "addStep"); return { submittedAt, result }; };
  const [first, second] = await Promise.all([submit(A), submit(B)]), gapMs = Math.abs(first.submittedAt - second.submittedAt);
  check("Both author at once", first.result === "ok" && second.result === "ok" && gapMs <= CONCURRENT_WINDOW_MS, { artifactId, verb: "addStep", pieces, submittedGapMs: gapMs, windowMs: CONCURRENT_WINDOW_MS });
  const converged = await settle(context, (read) => branchConvergenceV1(before, pieces, read), 180_000);
  check("Concurrent edits converge", converged.ok, { artifactId, locale: options.locale, before, pieces, a: converged.read?.a ?? [], b: converged.read?.b ?? [], treeA: converged.read?.treeA ?? [], treeB: converged.read?.treeB ?? [], error: converged.error });
  let head1: number | string | null = head0;
  for (let attempt = 0; attempt < 20 && !(typeof head1 === "number" && head1 >= head0 + 2); attempt++) head1 = (await waitForHubAdvanceV1(() => hubHead(options.hub, options.adminCapabilityFile, artifactId), typeof head1 === "number" ? head1 : head0, options.signal, 8, 250)) ?? head1;
  check("Hub commits both edits", typeof head1 === "number" && head1 >= head0 + 2, { artifactId, hubHead: [head0, head1] });
}

/** 🔌️ Runs the framework's short-outage witness with explicitly addressed Process cuts. */
async function reconnectJourney(context: Context): Promise<void> {
  const { A, B, check, plugin, pins, options, artifactId, transport, witness } = context;
  if (plugin !== "process" || pins.pluginVerbs[plugin] !== "addStep" || !transport || !witness) throw Error("Process reconnect requires Add Step, the owned transport and its typed witness");
  const stock = await freshTimber(context);
  await witness("initial");
  await selectPiece(B, stock);
  await stageCut(B, 0, pins.liveId);
  const baseline = await docText(A), head0 = await hubHead(options.hub, options.adminCapabilityFile, artifactId);
  if (typeof head0 !== "number" || !Number.isSafeInteger(head0)) throw Error("Reconnect witness requires an authoritative Hub head");
  const offline = await transport.duringDisconnect(async (signal) => {
    const abort = () => { void A.context.close().catch(() => undefined); void B.context.close().catch(() => undefined); };
    signal.addEventListener("abort", abort, { once: true });
    try {
      signal.throwIfAborted();
      await A.page.locator('[data-slot="window-body"]').last().click({ timeout: 2_000 });
      const responsive = await docText(A);
      if (await submitStagedVerb(B.page, "addStep") !== "ok") throw Error("B could not submit the offline cut");
      signal.throwIfAborted();
      await witness("offline", signal);
      const isolated = await docText(A), peer = await docText(B);
      const head = await waitForHubAdvanceV1(() => hubHead(options.hub, options.adminCapabilityFile, artifactId), head0, signal);
      if (head === null) throw Error("Hub did not commit B’s edit during the outage");
      return { responsive, isolated, peer, head };
    } finally { signal.removeEventListener("abort", abort); }
  }, options.signal);
  check("A responsive during outage", offline.responsive === baseline, { artifactId, view: short(offline.responsive) });
  check("B edits while A disconnected", offline.isolated === baseline, { artifactId, verb: "addStep", b: short(offline.peer), a: short(offline.isolated), hubHead: [head0, offline.head] });
  await witness("caught-up");
  check("same artifact catches up", true, { artifactId, a: short(await docText(A)), b: short(await docText(B)) });
  const resumed = await settle(context, (read) => reconnectInputV1(read) !== null, 60_000);
  const input = resumed.read && reconnectInputV1(resumed.read);
  if (!input) throw Error(`The caught-up split output is unavailable: ${resumed.error ?? "peer trees disagree"}`);
  await selectPiece(A, input);
  await stageCut(A, -0.09, pins.liveId);
  if (await submitStagedVerb(A.page, "addStep") !== "ok") throw Error("A could not submit the resumed cut");
  await witness("after-reconnect");
  const head2 = await waitForHubAdvanceV1(() => hubHead(options.hub, options.adminCapabilityFile, artifactId), offline.head, options.signal);
  if (head2 === null) throw Error("Hub did not commit A’s edit after reconnect");
  check("A edits after reconnect", true, { artifactId, verb: "addStep", a: short(await docText(A)), b: short(await docText(B)), hubHead: [offline.head, head2] });
}

const reconnectRequired = ["A creates + opens", "B opens via Space index", "presence 2/2", "every window accepts interaction", "A responsive during outage", "B edits while A disconnected", "same artifact catches up", "A edits after reconnect"] as const;
(JOURNEYS as Record<string, unknown>)["reconnect"] = { run: reconnectJourney, seed: "hub", shareRole: /author|autor/iu, memberRole: "author", checks: reconnectRequired.length, check: "two-human", required: reconnectRequired };
export { createReconnectWitness };

(JOURNEYS as Record<string, unknown>)["concurrent"] = { run: concurrentJourney, seed: "hub", shareRole: /author|autor/iu, memberRole: "author", checks: CONCURRENT_REQUIRED.length, check: "two-human", required: CONCURRENT_REQUIRED };
/** 🔌️ The concurrent journey records its own typed checks. */
export const createEditWitness = (): undefined => undefined;
