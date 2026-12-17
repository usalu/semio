/** ↩️ Process-specific two-author edit and actor-owned history journey. */
import { JOURNEYS } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🟦️.ts";
import { waitForHubAdvanceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🗄️head.ts";
import { awaitMounted, docText, hubHead, openSpace, undo } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🏠️space-creation-and-edits/🟦️.ts";
import { boot, clickRowAction, faultsSince, short, until, waitRow } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🔑️sessions/🟦️.ts";
import { submitStagedVerb } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import { readProcessSteps } from "../../../../../../../✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts";
import { freshTimber, selectPiece, settle, stageCut } from "./process-two-peer-journeys.ts";
import { splitBaselineV1, branchConvergenceV1, editCheckpointsV1, type Step } from "./process-two-peer-law.ts";

type Context = Parameters<(typeof JOURNEYS)["edit"]["run"]>[0];
type Stage = "initial" | "after-a" | "after-b" | "after-a-undo" | "after-b-undo" | "after-b-redo" | "reload";
type WitnessContext = Parameters<ReturnType<typeof import("../../../../../../../✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts").createEditWitness>["observe"]>[1];
const order: Stage[] = ["initial", "after-a", "after-b", "after-a-undo", "after-b-undo", "after-b-redo", "reload"];

/** 🔬️ Records the complete baseline-aware projections at all seven framework checkpoints. */
export function createEditWitness() {
 const readings: Step[][] = [];
 return { id: "Process Add Step state converges", async observe(stage: Stage, context: WitnessContext) {
  if (order[readings.length] !== stage) throw Error("Unexpected Process edit checkpoint");
  const deadline = Date.now() + 60_000;
  let last = "";
  while (Date.now() < deadline) {
   context.signal.throwIfAborted();
   try {
    const [a, b] = await Promise.all([readProcessSteps(context.a, context.signal, context.locale), readProcessSteps(context.b, context.signal, context.locale)]);
    if (JSON.stringify(a) !== JSON.stringify(b)) throw Error("Peer projections differ");
    const rows = [...readings, a];
    const ids = rows.map(row => row.map(step => step.id));
    const valid = a.every((step, index) => step.index === index && /^step-[a-z0-9-]+$/u.test(step.id) && step.kind === "Cut") && new Set(a.map(step => step.id)).size === a.length;
    const seed = ids[0]?.[0], first = ids[1]?.find(id => id !== seed), second = ids[2]?.find(id => !ids[1]?.includes(id));
    const expected = [[seed], [seed, first], [seed, first, second], [seed, second], [seed], [seed, second], [seed, second]][readings.length]!;
    if (!valid || expected.some(id => !id) || a.length !== expected.length || !expected.every(id => ids.at(-1)!.includes(id!))) throw Error("Unexpected Process step identities");
    if (rows.length === 7 && !editCheckpointsV1(rows)) throw Error("Process history checkpoint law failed");
    readings.push(a); return { a, b };
   } catch (error) { last = String(error); }
   await new Promise(resolve => setTimeout(resolve, 200));
  }
  throw Error(`Process ${stage} checkpoint failed: ${last}`);
 }};
}

/** 🤝️ Uses separate split outputs while retaining framework undo and reload receipts. */
async function editJourney(context: Context): Promise<void> {
 const { A, B, check, time, plugin, pins, options, artifactId, spaceId, misses, witness } = context;
 if (plugin !== "process" || pins.pluginVerbs[plugin] !== "addStep" || !witness) throw Error("Process edit requires Add Step and its witness");
 const stock = await freshTimber(context);
 await selectPiece(A, stock); await stageCut(A, 0, pins.liveId);
 if (await submitStagedVerb(A.page, "addStep") !== "ok") throw Error("Baseline cut failed");
 const baseline = await settle(context, splitBaselineV1, 180_000);
 if (!baseline.ok || !baseline.read) throw Error(`Baseline split failed: ${baseline.error ?? "peer mismatch"}`);
 const before = baseline.read.a, seed = before[0]!.id, pieces = [`${seed}#0`, `${seed}#1`];
 await witness("initial");
 const initial = [await docText(A), await docText(B)] as const;
 const head = () => hubHead(options.hub, options.adminCapabilityFile, artifactId);
 const head0 = await head();
 if (typeof head0 !== "number") throw Error("Edit requires an authoritative Hub head");
 await selectPiece(A, pieces[0]!); await stageCut(A, -0.09, pins.liveId);
 if (await submitStagedVerb(A.page, "addStep") !== "ok") throw Error("A cut failed");
 await witness("after-a");
 const authoredA = await settle(context, read => read.a.length === 2 && read.a.some(step => step.id === seed) && JSON.stringify(read.a) === JSON.stringify(read.b), 60_000);
 const aId = authoredA.read?.a.find(step => step.id !== seed)?.id;
 if (!authoredA.ok || !aId || ![authoredA.read!.treeA, authoredA.read!.treeB].every(tree => tree.some(edge => edge.id === aId && edge.parent === pieces[0]))) throw Error("A did not cut its selected piece");
 const afterA = [await docText(A), await docText(B)] as const, head1 = await waitForHubAdvanceV1(head, head0, options.signal);
 check("A edits → B sees", afterA[0] === afterA[1] && afterA[0] !== initial[0], { verb: "addStep", a: short(afterA[0]), b: short(afterA[1]), hubHead: [head0, head1] });
 await selectPiece(B, pieces[1]!); await stageCut(B, 0.09, pins.liveId);
 if (await submitStagedVerb(B.page, "addStep") !== "ok") throw Error("B cut failed");
 await witness("after-b");
 const branches = await settle(context, read => branchConvergenceV1(before, pieces, read), 60_000);
 const bId = branches.read?.a.find(step => step.id !== seed && step.id !== aId)?.id;
 if (!branches.ok || !bId || ![branches.read!.treeA, branches.read!.treeB].every(tree => tree.some(edge => edge.id === aId && edge.parent === pieces[0]) && tree.some(edge => edge.id === bId && edge.parent === pieces[1]))) throw Error(`Distinct authored branches did not converge: ${branches.error ?? "wrong tree"}`);
 const afterBoth = [await docText(A), await docText(B)] as const;
 check("B edits → A sees", afterBoth[0] === afterBoth[1] && afterBoth[0] !== afterA[0], { a: short(afterBoth[0]), b: short(afterBoth[1]) });
 const cursor = [A.lines.length, B.lines.length], headBeforeUndo = await head();
 const aUndo = await undo(A); await witness("after-a-undo");
 const afterUndo = [await docText(A), await docText(B)] as const, headAfterUndo = await head();
 const faults = [...faultsSince(A, cursor[0]!), ...faultsSince(B, cursor[1]!)];
 check("A undoes own (B's stays)", aUndo.undone && afterUndo[0] === afterUndo[1] && faults.length === 0 && typeof headBeforeUndo === "number" && typeof headAfterUndo === "number" && headAfterUndo > headBeforeUndo, { kind: "additive (A's element removed)", a: short(afterUndo[0]), b: short(afterUndo[1]), faults: faults.slice(0, 3), hubHead: [headBeforeUndo, headAfterUndo] });
 const bUndo = await undo(B); await witness("after-b-undo");
 const afterBUndo = [await docText(A), await docText(B)] as const;
 check("B undoes own (both back to the start)", bUndo.undone && afterBUndo[0] === initial[0] && afterBUndo[1] === initial[1], { a: short(afterBUndo[0]), b: short(afterBUndo[1]), initial: initial.map(short) });
 const bRedo = await undo(B, "redo"); await witness("after-b-redo");
 const settled = [await docText(A), await docText(B)] as const;
 check("B redoes own (both see it again)", bRedo.undone && settled[0] === settled[1] && settled[0] !== initial[0], { a: short(settled[0]), b: short(settled[1]) });
 for (const session of [A, B]) await session.page.reload({ waitUntil: "domcontentloaded" });
 for (const session of [A, B]) await boot(session);
 const times = await Promise.all([A, B].map(async session => { await openSpace(session, spaceId, misses); await waitRow(session.page, "artifact", artifactId, 90_000); const start = Date.now(); await clickRowAction(session.page, "artifact", artifactId, /^(open|öffnen)\b/iu); return (await awaitMounted(session, options.mountBudgetMs)).mountedAt - start; }));
 time("reopenAToMountedMs", times[0]!); time("reopenBToMountedMs", times[1]!);
 const converged = await until(async () => { const a = await docText(A), b = await docText(B); return a === settled[0] && b === settled[1] ? true : null; }, 45_000);
 await witness("reload");
 check("reload converges", converged !== null, { settled: settled.map(short), afterReload: [short(await docText(A)), short(await docText(B))], hubHead: await head() });
}

const required = ["A creates + opens", "B opens via Space index", "presence 2/2", "A edits → B sees", "B edits → A sees", "A undoes own (B's stays)", "B undoes own (both back to the start)", "B redoes own (both see it again)", "reload converges", "every window accepts interaction"];
(JOURNEYS as Record<string, unknown>)["edit"] = { run: editJourney, seed: "ui", shareRole: /author|autor/iu, memberRole: "author", checks: required.length, check: "two-human", required };
