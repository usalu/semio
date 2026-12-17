/** 🔭️ Exercises pointer and caret presence between two authenticated PDF editors. */
import { readFile, writeFile } from "node:fs/promises";
import { isDeepStrictEqual } from "node:util";
import { join } from "node:path";
import type { Locator } from "playwright";
import type { AppDefinition } from "@semio-tech/framework";
import { chromium, out, pdfPaneControls, root, selectConnectedOutputV1 } from "./journey-kit.ts";
import { receiveScriptProcessInvocation } from "@semio-tech/process/routing";
import { pdfTicketOutputV1, connectedEvidencePathV1 } from "./connected-output.ts";
import { insertThroughLiveMcp, saveThroughChrome } from "./probe-pdf-live-export.ts";
import { productFingerprint } from "./browser-fingerprint.ts";
import { observeEditorCores, type EditorCoreDelivery } from "./editor-core-observer.ts";
import { CONNECTED_AGENT_TEXT, CONNECTED_TEXT } from "./connected-pdf-evidence.mjs";
import { hubProbeCreationCatalog, hubProbeSignIn } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️testkit/📡️client-probe/🟦️.ts";
import { declaredNaturalMediaFileExportV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/📤️file/🟦️.ts";

await receiveScriptProcessInvocation(process.env, async invocation => {
await selectConnectedOutputV1(await connectedEvidencePathV1(await pdfTicketOutputV1(invocation, import.meta.dir), process.env.PDF_JOURNEY_OUT));
const hub = process.env.PDF_CONNECTED_HUB_URL;
const serve = process.env.PDF_PANE_URL;
const assets = process.env.PDF_CONNECTED_ASSETS_ROOT;
if (!hub || !serve || !assets) throw new Error("The connected Hub, browser and verified private assets are required");
const pdf = join(assets, "modules", "📘️stdio-pdf");
const product = await productFingerprint(pdf);
const descriptor = JSON.parse(await readFile(join(pdf, "🔣️.json"), "utf8")) as { manifest: { apps: readonly AppDefinition[] } };
const app = descriptor.manifest.apps.find(candidate => candidate.id === "s.stdio.pdf@1.7/*#editor");
const declaration = app?.commands?.find(command => command.id === "exportMediaFile");
const nativePort = declaration?.args.find(arg => arg.id === "outputPort");
const format = { formatKind: "s.stdio.pdf@1.7", mediaType: "application/pdf", binary: true };
const semantics = declaration?.semantics;
const exportDeclaration = {
  inPalette: declaration?.inPalette,
  audience: semantics && "audience" in semantics ? semantics.audience : undefined,
  outputPort: app && nativePort?.presentation?.kind === "hidden" ? declaredNaturalMediaFileExportV1(app, format, "document.pdf")?.outputPort : undefined,
};
const humans = [1, 2].map(index => {
  const email = process.env[`SEMIO_TWO_HUMAN_USER${index}_EMAIL`];
  const password = process.env[`SEMIO_TWO_HUMAN_USER${index}_PASSWORD`];
  if (!email || !password) throw new Error(`Local test credentials are required for participant ${index}`);
  return { label: `user${index}`, email, password };
});

const twoHuman = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human");
const { boot, clickRowAction, openSessions, readStatus, signIn, until, waitRow } = await import(join(twoHuman, "🔑️sessions/🟦️.ts")) as typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🔑️sessions/🟦️.ts");
const { awaitMounted, createArtifact, creatableKinds, openSpace, settleHome } = await import(join(twoHuman, "🏠️space-creation-and-edits/🟦️.ts")) as typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🏠️space-creation-and-edits/🟦️.ts");
const { seedSharedSpaceThroughHub } = await import(join(twoHuman, "🧭️journeys/🟦️.ts")) as typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧭️journeys/🟦️.ts");

const browser = await chromium.launch();
const evidence: Record<string, unknown> = { schema: "semio.pdf.connected-acceptance/v1", product };
const sessions = await openSessions(browser, [serve, serve], humans, "en-US").catch(async error => { await browser.close(); throw error; });
const a = sessions[0]!;
const b = sessions[1]!;
const observers: Awaited<ReturnType<typeof observeEditorCores>>[] = [];
const deliveries: EditorCoreDelivery[] = [];
const marker = CONNECTED_TEXT;
const budget = 60_000;
const misses: unknown[] = [];

try {
  for (const session of sessions) observers.push(await observeEditorCores(session.context, session.page, serve, pdf, product));
  for (const session of sessions) {
    await session.page.setViewportSize({ width: 2400, height: 1000 });
    await boot(session);
    await signIn(session);
    if (!(await settleHome(session))) throw new Error(`Home did not settle for ${session.human.label}`);
  }
  const space = await seedSharedSpaceThroughHub(hub, a.human, b.human.email, "author", `PDF presence ${Date.now()}`);
  const session = await hubProbeSignIn(hub, a.human.email, a.human.password, "pdf-peer-catalog");
  const catalog = await hubProbeCreationCatalog(hub, session, space);
  evidence.catalogGeneration = catalog.generationId;
  await openSpace(a, space, misses);
  const kinds = await creatableKinds(a);
  evidence.offeredKinds = kinds.map(kind => ({ id: kind.kindId, label: kind.label }));
  const pdfKind = kinds.find(kind => /(?:^|[.])pdf(?:$|[.])/u.test(kind.kindId) && /1\.7/u.test(kind.value));
  if (!pdfKind) throw new Error("The hub's creation catalog offered no PDF 1.7 dialect");
  const document = await createArtifact(a, marker, pdfKind, budget);
  evidence.artifact = { space, document, kind: pdfKind.kindId };
  await awaitMounted(a, budget);
  const localActor = await until(async () => {
    const status = await readStatus(a.page);
    return status.peers.length === 1 ? status.peers[0] : null;
  }, 30_000);
  if (!localActor) throw new Error("The author must appear in the PDF roster before the second human opens it");
  evidence.localActor = localActor;
  await openSpace(b, space, misses);
  await waitRow(b.page, "artifact", document, budget);
  await clickRowAction(b.page, "artifact", document, /^open\b/iu);
  await awaitMounted(b, budget);
  const joined = await until(async () => {
    const [first, second] = await Promise.all([readStatus(a.page), readStatus(b.page)]);
    return first.peers.length === 2 && second.peers.length === 2 ? [first, second] : null;
  }, 30_000);
  evidence.joined = joined;
  const paths = sessions.map(session => new URL(session.page.url()).pathname);
  evidence.paths = paths;
  if (joined === null || paths[0] !== paths[1]) throw new Error("Both authenticated users must open the same PDF");

  const controls = pdfPaneControls(a.page);
  if (await controls.press("insert-text") !== "ok") throw new Error("Insert Text command was unavailable");
  for (const [key, value] of Object.entries({ page: "1", x: "72", y: "700", text: marker, height: "14" })) {
    await (await controls.field("insert-text", key)).fill(value);
  }
  if (await controls.submit("insert-text") !== "ok") throw new Error("Insert Text form was unavailable");
  const row = b.page.getByRole("button", { name: `Text: ${marker}`, exact: true });
  await row.waitFor({ state: "visible", timeout: 30_000 });
  evidence.remoteText = marker;

  const pointer = await (async () => {
    const canvas = b.page.locator(".semio-canvas-2d-host canvas").first();
    const remotePointer = a.page.getByTestId("peer-cursor").first();
    await b.page.mouse.move(0, 0);
    await remotePointer.waitFor({ state: "hidden", timeout: 8000 });
    await canvas.hover({ timeout: 10_000 });
    const marker = await observeMarker(remotePointer);
    await b.page.mouse.move(0, 0);
    const cleared = marker !== null && await remotePointer.waitFor({ state: "hidden", timeout: 8000 }).then(() => true, () => false);
    return { pass: marker !== null && cleared, appeared: marker !== null, marker, cleared };
  })().catch(error => ({ pass: false, error: String(error) }));
  evidence.pointer = pointer;

  const caret = await (async () => {
    await row.click({ timeout: 10_000 });
    const text = b.page.locator('[id="window:pdf.object/pdf-object-text"]').first();
    await text.click({ timeout: 10_000 });
    await text.press("End");
    const remoteCaret = a.page.getByTestId("peer-caret").first();
    const marker = await observeMarker(remoteCaret);
    await text.press("Tab");
    const cleared = marker !== null && await remoteCaret.waitFor({ state: "hidden", timeout: 8000 }).then(() => true, () => false);
    return { pass: marker !== null && cleared, appeared: marker !== null, marker, cleared };
  })().catch(error => ({ pass: false, error: String(error) }));
  evidence.caret = caret;

  const history = await (async () => {
    const undo = await controls.press("undo");
    const undone = undo === "ok" && await row.waitFor({ state: "hidden", timeout: 15_000 }).then(() => true, () => false);
    const redo = await controls.press("redo");
    const redone = redo === "ok" && await row.waitFor({ state: "visible", timeout: 15_000 }).then(() => true, () => false);
    return { pass: undone && redone, undo, undone, redo, redone };
  })().catch(error => ({ pass: false, error: String(error) }));
  evidence.history = history;

  const agentMarker = CONNECTED_AGENT_TEXT;
  const agent = await insertThroughLiveMcp(a, b, hub, space, document, agentMarker, present => Promise.all(sessions.map(session =>
    session.page.getByRole("button", { name: `Text: ${agentMarker}`, exact: true }).waitFor({ state: present ? "visible" : "hidden", timeout: 30_000 }).then(() => true, () => false),
  ))).catch(error => ({ pass: false, error: String(error) }));
  evidence.agent = agent;
  const exported = await saveThroughChrome(a.page, marker, agentMarker)
    .then(result => ({ ...result, ...exportDeclaration, pass: result.pass && exportDeclaration.audience === "chrome" && exportDeclaration.outputPort === "artifact:native" }))
    .catch(error => ({ pass: false, error: String(error) }));
  evidence.export = exported;
  deliveries[1] = await observers[1]!();
  await b.context.close();
  const peerCleanup = await until(async () => {
    const status = await readStatus(a.page);
    return status.peers.length === 1 && status.peers[0] === localActor ? true : null;
  }, 35_000) === true;
  evidence.peerCleanup = peerCleanup;
  evidence.pass = pointer.pass && caret.pass && history.pass && agent.pass && exported.pass && peerCleanup;
  if (!evidence.pass) process.exitCode = 1;
} catch (error) {
  evidence.error = String(error);
  process.exitCode = 1;
} finally {
  evidence.misses = misses;
  evidence.status = await Promise.allSettled(sessions.map(session => readStatus(session.page)));
  evidence.faults = sessions.map(session => session.lines.slice(-80));
  for (let index = 0; index < observers.length; index++) {
    if (!deliveries[index]) {
      try { deliveries[index] = await observers[index]!(); }
      catch (error) { evidence.error = `Connected delivery capture failed: ${String(error)}`; process.exitCode = 1; }
    }
  }
  evidence.served = deliveries;
  if (!deliveries[0]?.verified || !deliveries[1]?.verified) { evidence.pass = false; process.exitCode = 1; }
  evidence.closed = await browser.close().then(() => true, () => false);
  evidence.productStable = await productFingerprint(pdf).then(files => isDeepStrictEqual(product, files), () => false);
  if (evidence.closed !== true || evidence.productStable !== true) {
    evidence.pass = false;
    evidence.error = "The connected browser cleanup or staged PDF identity check failed";
    process.exitCode = 1;
  }
  await writeFile(join(out, "connected-pdf-peers.json"), JSON.stringify(evidence, null, 2));
}

/** 📍️ Captures a painted remote overlay and its actor from the receiving browser. */
async function observeMarker(locator: Locator) {
  await locator.waitFor({ state: "visible", timeout: 8000 });
  return locator.evaluate(element => {
    const { x, y, width, height, right, bottom } = element.getBoundingClientRect();
    const actor = element.getAttribute("data-peer-actor");
    return actor && right > 0 && bottom > 0 && x < innerWidth && y < innerHeight ? { x, y, width, height, actor } : null;
  });
}
});
