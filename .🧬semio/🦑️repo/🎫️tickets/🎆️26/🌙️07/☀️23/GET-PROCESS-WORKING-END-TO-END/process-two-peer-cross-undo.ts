/** ⏪️ Two Process authors undo distinct branches and reject a foreign history transition. */
import { hubProbeOpenDocument, hubProbeSignIn } from "@semio-tech/framework-os/modules/directory/testkit/client-probe";
import { JOURNEYS } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🟦️.ts";
import { waitForHubAdvanceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🗄️head.ts";
import { docText, hubHead, undo } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🏠️space-creation-and-edits/🟦️.ts";
import { faultsSince, pause, short, until } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🔑️sessions/🟦️.ts";
import { submitStagedVerb } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import { freshTimber, selectPiece, settle, stageCut } from "./process-two-peer-journeys.ts";
import { crossUndoStateV1, splitBaselineV1, type Projection } from "./process-two-peer-law.ts";

type Context = Parameters<(typeof JOURNEYS)["edit"]["run"]>[0];

/** 🧾️ Reads the generic framework protocol's typed foreign-transition rejection. */
function rejectionText(ack: any): string {
 const rejected = (ack?.stages ?? []).map((stage: any) => stage?.Applied?.outcome?.Rejected).find((outcome: any) => outcome !== undefined);
 if (!rejected) return "";
 const messages = Array.isArray(rejected.messages) || rejected.messages instanceof Uint8Array ? new TextDecoder().decode(Uint8Array.from(rejected.messages)) : "";
 return `${String(rejected.reason ?? "")} ${messages}`;
}

/** ⏪️ Shapes the same forged revert envelope as the framework cross-undo journey. */
function revertTransitionEnvelope(documentId: string, mutationIds: readonly string[]): Record<string, unknown> {
 const payload: number[] = [0];
 const varint = (value: number): void => { let rest = value; while (rest >= 0x80) { payload.push((rest & 0x7f) | 0x80); rest >>>= 7; } payload.push(rest); };
 varint(mutationIds.length);
 for (const id of mutationIds) { const utf8 = new TextEncoder().encode(id); varint(utf8.length); payload.push(...utf8); }
 return { mutation_id: `transition-crafted-${crypto.randomUUID()}`, document_id: documentId, actor: "", dependencies: [...mutationIds], observed: null, target: [], diff: { schema: "semio.history.transition", payload }, inverse: { schema: "semio.history.transition", payload: [] }, timestamp: { actor: 1, physical_ms: Date.now(), logical: 0 }, transaction: null, verb: null };
}

/** 🌳️ Performs the framework checks using the actual two Process derivation trees. */
async function crossUndoJourney(context: Context): Promise<void> {
 const { A, B, check, plugin, pins, options, artifactId, spaceId } = context;
 if (plugin !== "process" || pins.pluginVerbs[plugin] !== "addStep") throw Error("Process cross-undo requires Add Step");
 const stock = await freshTimber(context);
 await selectPiece(A, stock); await stageCut(A, 0, pins.liveId);
 if (await submitStagedVerb(A.page, "addStep") !== "ok") throw Error("Baseline cut failed");
 const baseline = await settle(context, splitBaselineV1, 180_000);
 if (!baseline.ok || !baseline.read) throw Error(`Shared split failed: ${baseline.error ?? "peer mismatch"}`);
 const seed = baseline.read.a[0]!.id, pieces = [`${seed}#0`, `${seed}#1`];
 const crafted = await hubProbeSignIn(options.hub, B.human.email, B.human.password, "twohumanundo").then(token => hubProbeOpenDocument(options.hub, token, spaceId, artifactId, `two-human-undo-${Date.now()}`));
 const head = () => hubHead(options.hub, options.adminCapabilityFile, artifactId);
 const text = async () => [short(await docText(A)), short(await docText(B))] as const;
 try {
  await pause(A, 2_000);
  const relayedBeforeA = crafted.relayedEnvelopes().length, initialHead = await head();
  if (typeof initialHead !== "number") throw Error("Cross-undo requires an authoritative Hub head");
  await selectPiece(A, pieces[0]!); await stageCut(A, -0.09, pins.liveId);
  if (await submitStagedVerb(A.page, "addStep") !== "ok") throw Error("A cut failed");
  const first = await settle(context, read => read.a.length === 2 && read.a.some(step => step.id === seed) && JSON.stringify(read.a) === JSON.stringify(read.b), 60_000);
  const aId = first.read?.a.find(step => step.id !== seed)?.id;
  if (!first.ok || !first.read || !aId || !crossUndoStateV1(seed, aId, "step-pending", [aId], first.read)) throw Error("A did not author its selected output");
  const headA = await waitForHubAdvanceV1(head, initialHead, options.signal);
  const aOperations = await until(async () => { const ids = crafted.relayedEnvelopes().slice(relayedBeforeA).filter(envelope => envelope?.diff?.schema !== "semio.history.transition").map(envelope => String(envelope.mutation_id)); return ids.length ? ids : null; }, 30_000);
  if (headA === null || !aOperations) throw Error("A's committed operations were not relayed");
  const textsA = await text();
  check("A edits → B sees", true, { artifactId, verb: "addStep", seed, aId, pieces, a: first.read.a, b: first.read.b, treeA: first.read.treeA, treeB: first.read.treeB, hubHead: [initialHead, headA], view: textsA });
  await selectPiece(B, pieces[1]!); await stageCut(B, 0.09, pins.liveId);
  if (await submitStagedVerb(B.page, "addStep") !== "ok") throw Error("B cut failed");
  const both = await settle(context, read => read.a.length === 3 && read.a.some(step => step.id === seed) && read.a.some(step => step.id === aId) && JSON.stringify(read.a) === JSON.stringify(read.b), 60_000);
  const bId = both.read?.a.find(step => step.id !== seed && step.id !== aId)?.id;
  if (!both.ok || !both.read || !bId || !crossUndoStateV1(seed, aId, bId, [aId, bId], both.read)) throw Error("B did not author its selected output");
  const headB = await waitForHubAdvanceV1(head, headA, options.signal);
  if (headB === null) throw Error("B's cut did not reach the Hub");
  check("B edits → A sees", true, { artifactId, seed, aId, bId, pieces, a: both.read.a, b: both.read.b, treeA: both.read.treeA, treeB: both.read.treeB, hubHead: [headA, headB] });
  const cursor = [A.lines.length, B.lines.length];
  const state = async (present: readonly string[]): Promise<Projection> => {
   const result = await settle(context, read => crossUndoStateV1(seed, aId, bId, present, read), 60_000);
   if (!result.ok || !result.read) throw Error(`Actor history did not converge: ${result.error ?? "wrong identities"}`);
   return result.read;
  };
  const transition = async (session: typeof A, verb: "undo" | "redo", before: number, present: readonly string[]) => {
   await undo(session, verb); const read = await state(present), after = await waitForHubAdvanceV1(head, before, options.signal);
   if (after === null) throw Error(`${verb} did not advance the Hub`);
   return { read, after };
  };
  const bUndo = await transition(B, "undo", headB, [aId]);
  check("B's undo withdraws only B's edit", true, { artifactId, seed, aId, bId, ...bUndo.read, hubHead: [headB, bUndo.after] });
  await undo(B); const stillA = await state([aId]), head2 = await head();
  const faults = [...faultsSince(A, cursor[0]!), ...faultsSince(B, cursor[1]!)];
  check("B's next undo leaves A's edit alone", faults.length === 0, { artifactId, seed, aId, bId, ...stillA, hubHead: [bUndo.after, head2], faults: faults.slice(0, 3) });
  if (typeof head2 !== "number") throw Error("Hub head is unavailable");
  const bRedo = await transition(B, "redo", head2, [aId, bId]);
  check("B's redo restores only B's edit", true, { artifactId, seed, aId, bId, ...bRedo.read, hubHead: [head2, bRedo.after] });
  const aUndo = await transition(A, "undo", bRedo.after, [bId]);
  check("A's undo under B's later edit keeps B's edit", true, { artifactId, seed, aId, bId, ...aUndo.read, hubHead: [bRedo.after, aUndo.after] });
  const aRedo = await transition(A, "redo", aUndo.after, [aId, bId]);
  check("A's redo restores A's edit under B's", true, { artifactId, seed, aId, bId, ...aRedo.read, hubHead: [aUndo.after, aRedo.after] });
  const forged = revertTransitionEnvelope(artifactId, aOperations);
  const answered = await hubProbeSignIn(options.hub, B.human.email, B.human.password, "twohumanundo")
   .then(token => hubProbeOpenDocument(options.hub, token, spaceId, artifactId, `two-human-undo-submit-${Date.now()}`))
   .then(async submitter => { try { return await submitter.submitEnvelopes(1, [forged]).catch(async (error: unknown) => ({ accepted: false, ack: null, unanswered: String(error instanceof Error ? error.message : error).slice(0, 80), socketClosed: await submitter.ended(5_000) })); } finally { submitter.close(); } });
  await pause(A, 6_000);
  const afterCraft = await state([aId, bId]), persisted = crafted.relayedEnvelopes().some(envelope => String(envelope?.mutation_id) === forged.mutation_id), refusal = rejectionText(answered.ack), headAfterCraft = await head();
  check("the hub refuses another actor's crafted undo of A's edit, and nothing changes", answered.ack !== null && !answered.accepted && refusal.includes("history.foreign-transition") && !persisted && headAfterCraft === aRedo.after && JSON.stringify(afterCraft) === JSON.stringify(aRedo.read), { artifactId, seed, aId, bId, ...afterCraft, aOperations, hubAccepted: answered.accepted, refusal: refusal.slice(0, 240), persisted, hubHead: [aRedo.after, headAfterCraft] });
 } finally { crafted.close(); }
}

const required = ["A creates + opens", "B opens via Space index", "presence 2/2", "every window accepts interaction", "A edits → B sees", "B edits → A sees", "A's undo under B's later edit keeps B's edit", "A's redo restores A's edit under B's", "B's undo withdraws only B's edit", "B's redo restores only B's edit", "B's next undo leaves A's edit alone", "the hub refuses another actor's crafted undo of A's edit, and nothing changes"];
(JOURNEYS as Record<string, unknown>)["cross-undo"] = { run: crossUndoJourney, seed: "hub", shareRole: /author|autor/iu, memberRole: "author", checks: required.length, check: "two-human-cross-undo", required };
/** 🔌️ The journey records its own typed cross-undo checks. */
export const createEditWitness = (): undefined => undefined;
