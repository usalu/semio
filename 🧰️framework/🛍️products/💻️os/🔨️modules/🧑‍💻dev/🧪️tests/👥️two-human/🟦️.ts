import { OPENED_CHECKS_COMPLETE_V1, firstFailureV1, openedCheckNameV1, openedChecksPassV1, openedPhasesPassV1, openedViewerScopeV1, openedEditorsScopeV1, editWitnessCompleteV1, reconnectWitnessCompleteV1, runOpenedChecksV1, reloadOpenedDocumentV1, type OpenedActorV1, type OpenedArtifactChecksV1, type OpenedPhaseCheckV1, type EditWitnessV1, type WitnessStageV1 } from "./🧩️opened/🟦️.ts";
import { DEV_HUB_TEST_PEOPLE_V1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/🧑️test-people/🟦️.ts";
import { openedUiOwnerV1 } from "./🧩️opened/🔒️adapter/🟦️.ts";
import { checkScriptInvocation, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withPreparedBrowserV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🚀️startup/🟦️.ts";
import {ensureRepositoryBrowserPathV1,prepareRepositoryBrowserV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import {retainedTwoHumanRootsV1,retainedTwoHumanWitnessV1,type RetainedTwoHumanRootsV1} from "./retained-roots";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {requireRetainedHubChildCustodyV1,type RetainedHubChildCustodyV1} from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🪪️custody/🟦️.ts";
import {requireRetainedProcessRuntimeEntryV1,retainedProcessWitnessEntryV1} from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🪪️custody/🔍️runtime/🟦️.ts";
/** 👥️ Two humans, one hub, every kind the hub can create — driven in two isolated browser profiles of the React `s` shell.
 *
 * Per kind the hub's creation catalog offers: A creates it from the Space app (the creation saga opens it for A), B opens it
 * from the Space index, both presence rosters hold two peers, every document window takes focus with no owner fault, A
 * edits → B sees it, B edits → A sees it, A undoes their OWN edit (B's stays), B undoes theirs (both back to the start), B
 * redoes (both see it again), both reload and reopen and converge. One row per kind; per-kind faults; screenshots on failure.
 * The document is witnessed as the human sees it (window-body text plus element / SVG / canvas counts and a key digest)
 * and, when an admin capability file is given, as the hub holds it (`headSeq`). Locale: the browser language both profiles
 * boot in (`en` → `en-US`, `de` → `de-DE`).
 *
 * Promoted from the session-12/13 ticket harness `wp-c10`/`wp-c11` (`c11-collab-matrix.mjs`, `c11-lib.mjs`,
 * `c11-journey.mjs`, ticket 26/09/23); the edit verbs and staged arguments are the program matrix's pins.
 * @see ../🧮️program-matrix/🟦️.ts
 * @see ../🤝️collaboration/🟦️.ts — the fresh-local-hub collaboration story
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { browserLaunchOptionsV1, launchBrowserV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { readMatrixPins, withDevServe } from "../🧮️program-matrix/🟦️.ts";
import { acceptanceCheckResult, publishAcceptanceCheckResult, withAcceptanceRecord } from "@semio-tech/repo-test/acceptance/orchestration";
import { activate, boot, clickRowAction, dialog, faultsSince, type Human, openSessions, pause, readStatus, selectOption, type Session, signIn, started, submitDialog, until, waitNamedRow, waitRow } from "./🔑️sessions/🟦️.ts";
import { awaitMounted, awaitSharedSpace, creatableKinds, createArtifact, openSpace, PLUGIN_BY_KIND, settleHome } from "./🏠️space-creation-and-edits/🟦️.ts";
import type { KindRow, KindTimings, TwoHumanJourney, TwoHumanOptions, TwoHumanReport } from "./📋️run-types/🟦️.ts";
import {requiredJourneyChecksPass} from "./📋️run-types/🟦️.ts";
import { JOURNEYS, seedSharedSpaceThroughHub } from "./🧭️journeys/🟦️.ts";
import {createDocumentTransportControl} from "./📡️transport/🟦️.ts";
import reconnectPolicy from "./🧭️journeys/🧬️reconnect.json";

//#region 🔖️TwoHuman
/** 👥️ Runs the two-human journey over every selected creatable kind; the report is flushed after every kind and the
 * signal ends the run after the current kind. */
export async function runTwoHuman(repoRoot: string, options: TwoHumanOptions, opened?: OpenedArtifactChecksV1, createWitness?: () => EditWitnessV1): Promise<TwoHumanReport> {
  const transport=options.journey==="reconnect"?await createDocumentTransportControl(options.hub,reconnectPolicy.maximumOfflineMs,options.serves):undefined;
  try{return await runTwoHumanWithTransport(repoRoot,options,transport,opened,createWitness)}finally{await transport?.close()}
}

async function runTwoHumanWithTransport(repoRoot:string,options:TwoHumanOptions,transport?:Awaited<ReturnType<typeof createDocumentTransportControl>>,opened?:OpenedArtifactChecksV1,createWitness?:()=>EditWitnessV1):Promise<TwoHumanReport>{
  const pins = readMatrixPins();
  const outDir = join(options.outDir, options.tag);
  mkdirSync(outDir, { recursive: true });
  const browserLocale = options.locale === "de" ? "de-DE" : "en-US";
  const report: TwoHumanReport = { tag: options.tag, journey: options.journey, hub: options.hub, serves: options.serves, locale: browserLocale, startedAt: new Date().toISOString(), spaceId: options.spaceId, kinds: [], rows: [], misses: [] };
  ensureRepositoryBrowserPathV1(repoRoot,process.env);
  const launch=browserLaunchOptionsV1();
  const browser = await launchBrowserV1(transport?{...launch,args:[...launch.args,"--proxy-bypass-list=<-loopback>"]}:launch);
  const sessions = await openSessions(browser, options.serves, options.humans, browserLocale,transport?.proxyUrl).catch(async error=>{await browser.close();throw error});
  const A = sessions[0]!;
  let B = sessions[1]!;
  const flush = (): void => {
    writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2));
    writeFileSync(join(outDir, "console.txt"), sessions.flatMap((session) => session.lines.map((line) => `${session.human.label} ${line}`)).join("\n"));
  };
  const shot = (session: Session, name: string): Promise<void> => session.page.screenshot({ path: join(outDir, `${name}-${session.human.label}.png`) }).then(() => undefined, () => undefined);
  const log = (line: string): void => console.log(`[two-human] ${line}`.slice(0, 1600));
  try {
    for (const session of [A, B]) await boot(session);
    for (const session of [A, B]) await signIn(session);
    for (const session of [A, B]) await settleHome(session);
    let spaceId = options.spaceId;
    if (spaceId === null && JOURNEYS[options.journey].seed === "hub") {
      spaceId = await seedSharedSpaceThroughHub(options.hub, A.human, B.human.email, JOURNEYS[options.journey].memberRole, `Two Human ${options.tag} ${Date.now() % 100000}`);
    } else if (spaceId === null) {
      const spaceName = `Two Human ${options.tag} ${Date.now() % 100000}`;
      await activate(A.page, "s-home-create-space");
      await dialog(A.page).waitFor({ state: "visible", timeout: 20_000 });
      await A.page.locator("#name").fill(spaceName);
      await selectOption(A.page, "kind", /studio/iu);
      await selectOption(A.page, "visibility", /public|öffentlich/iu);
      await submitDialog(A.page);
      spaceId = await waitNamedRow(A.page, "space", spaceName, 90_000);
      await clickRowAction(A.page, "space", spaceId, /^(share|teilen)\b/iu);
      await dialog(A.page).waitFor({ state: "visible", timeout: 20_000 });
      await A.page.locator("#email").fill(B.human.email);
      await selectOption(A.page, "role", JOURNEYS[options.journey].shareRole);
      await submitDialog(A.page);
      await awaitSharedSpace(B, spaceId, report.misses);
    }
    report.spaceId = spaceId;
    log(`space ${spaceId}`);
    await openSpace(A, spaceId, report.misses);
    await openSpace(B, spaceId, report.misses);
    const kinds = (await creatableKinds(A)).filter((kind) => options.kinds.length === 0 || options.kinds.includes(kind.kindId));
    report.kinds = kinds.map((kind) => kind.kindId);
    log(`kinds ${report.kinds.join(", ")}`);
    flush();
    for (const [index, kind] of kinds.entries()) {
      if (options.signal.aborted) {
        report.cancelled = true;
        log("cancelled; the report keeps every finished kind");
        break;
      }
      const cursors = [A.lines.length, B.lines.length] as const;
      const row: KindRow = { kindId: kind.kindId, label: kind.label, checks: {}, faults: { A: [], B: [] }, pass: false };
      const duplicateChecks=new Set<string>();
      const check = (name: string, pass: boolean, detail: unknown): void => {
        if(name in row.checks)duplicateChecks.add(name);
        row.checks[name] = { pass, detail };
        log(`  ${kind.kindId} ${name}: ${pass ? "PASS" : "FAIL"} ${typeof detail === "string" ? detail : JSON.stringify(detail)}`);
      };
      try {
        await openSpace(A, spaceId, report.misses);
        const createdAt = Date.now();
        const artifactId = await createArtifact(A, `Two Human ${kind.kindId} ${Date.now() % 100000}`, kind, options.mountBudgetMs);
        row.artifactId = artifactId;
        const shellA = await awaitMounted(A, options.mountBudgetMs);
        row.timings = { createToMountedMs: shellA.mountedAt - createdAt, createStartedAtMs: createdAt - started };
        const plugin = /^s\.([a-z0-9-]+)\./u.exec(String((JSON.parse(kind.value) as { dialect?: { artifactKind?: string } }).dialect?.artifactKind ?? ""))?.[1] ?? PLUGIN_BY_KIND[kind.kindId] ?? "";
        row.plugin = plugin;
        check("A creates + opens", true, { artifactId, windows: shellA.windowIds });
        await openSpace(B, spaceId, report.misses);
        await waitRow(B.page, "artifact", artifactId, 90_000);
        const openedAt = Date.now();
        await clickRowAction(B.page, "artifact", artifactId, /^(open|öffnen)\b/iu);
        const shellB = await awaitMounted(B, options.mountBudgetMs);
        row.timings = { ...row.timings, openRowToMountedMs: shellB.mountedAt - openedAt, openStartedAtMs: openedAt - started };
        check("B opens via Space index", true, { windows: shellB.windowIds });
        const bothPresent = () => until(async () => {
          const [a, b] = [await readStatus(A.page), await readStatus(B.page)];
          return a.peers.length === 2 && b.peers.length === 2 ? { a: a.peerLabels, b: b.peerLabels } : null;
        }, 45_000);
        const haltOnFailure = (): void => {
          const failed = firstFailureV1(row.checks);
          if (failed !== null) throw Error(`stopped at the first failing check: ${failed}`);
        };
        const presence = await bothPresent();
        check("presence 2/2", presence !== null, presence ?? { a: (await readStatus(A.page)).peers, b: (await readStatus(B.page)).peers });
        const reload = async (actor: OpenedActorV1): Promise<void> => {
          const session = actor === "a" ? A : B;
          const abort = () => { void session.page.close().catch(() => undefined); };
          options.signal.addEventListener("abort", abort, { once: true });
          try {
            await reloadOpenedDocumentV1({
              reload: () => session.page.reload({ waitUntil: "domcontentloaded" }),
              boot: () => boot(session),
              openSpace: () => openSpace(session, spaceId, report.misses),
              findDocument: () => waitRow(session.page, "artifact", artifactId, 90_000),
              openDocument: () => clickRowAction(session.page, "artifact", artifactId, /^(open|öffnen)\b/iu),
              awaitMounted: () => awaitMounted(session, options.mountBudgetMs),
              awaitBound: async () => {
                await session.page.locator(`[data-surface-space-id="${spaceId}"][data-surface-document-id="${artifactId}"]`).first().waitFor({ state: "visible", timeout: 45_000 });
                const peers = await until(async () => { options.signal.throwIfAborted(); const [a, b] = await Promise.all([readStatus(A.page), readStatus(B.page)]); return a.peers.length === 2 && b.peers.length === 2 ? true : null; }, 45_000);
                if (peers === null) throw Error("Presence did not recover after the reload");
              },
            }, options.signal);
          } finally { options.signal.removeEventListener("abort", abort); }
        };
        const windowCursor = [A.lines.length, B.lines.length] as const;
        const windowClicks:boolean[]=[];
        for (const session of [A, B])
          for (const windowId of shellA.windowIds) {
            windowClicks.push(await session.page.locator(`[data-window-id="${windowId}"]`).first().click({ position: { x: 40, y: 8 }, force: true }).then(()=>true,()=>false));
            await pause(session, 800);
          }
        const windowFaults = [...faultsSince(A, windowCursor[0]), ...faultsSince(B, windowCursor[1])];
        check("every window accepts interaction", windowFaults.length === 0 && shellA.windowIds.length > 0 && windowClicks.every(Boolean), { windows: shellA.windowIds, clicks:windowClicks, faults: windowFaults.slice(0, 4) });
        if (opened) haltOnFailure();
        const time = (name: keyof KindTimings, value: number | null): void => {
          if (value !== null) row.timings = { ...row.timings, [name]: value };
        };
        const witness = createWitness?.(), stages: unknown[] = [];
        if (witness && options.journey !== "edit" && options.journey !== "reconnect") throw Error("Witness requires the edit or reconnect journey");
        const observe = witness ? async (stage: WitnessStageV1, signal: AbortSignal = options.signal) => {
          const aOwner = openedUiOwnerV1(A.page, signal), bOwner = openedUiOwnerV1(B.page, signal);
          try {
            const attrs = ["data-surface-role", "data-surface-space-id", "data-surface-document-id", "data-surface-session-instance-id", "data-surface-window-id"];
            const scope = (body: Awaited<ReturnType<typeof aOwner.ui.observe>>[number]) => ({ visible: body.visible, role: body.attributes[attrs[0]!] ?? "", space: body.attributes[attrs[1]!] ?? "", document: body.attributes[attrs[2]!] ?? "", instance: body.attributes[attrs[3]!] ?? "", window: body.attributes[attrs[4]!] ?? "" });
            const bound = await until(async () => { signal.throwIfAborted(); const [a, b] = await Promise.all([aOwner.ui.observe("[data-surface-role]", attrs, false), bOwner.ui.observe("[data-surface-role]", attrs, false)]); const aa = a.map(scope), bb = b.map(scope); return openedEditorsScopeV1(aa, bb, spaceId, artifactId) ? { a: aa, b: bb } : null; }, 45_000);
            if (!bound) throw Error(`edit witness ${stage}: editor scope mismatch`);
            const value = await witness.observe(stage, { spaceId, documentId: artifactId, locale: options.locale, signal, a: aOwner.ui, b: bOwner.ui });
            signal.throwIfAborted();
            stages.push({ ...value, stage, spaceId, documentId: artifactId, binding: bound });
          } finally { await Promise.all([aOwner.finish(), bOwner.finish()]); }
        } : undefined;
        try {
          await JOURNEYS[options.journey].run({ A, B, check, time, plugin, pins, options, spaceId, artifactId, misses: report.misses,transport, witness: observe });
          if (witness) check(witness.id, (options.journey === "reconnect" ? reconnectWitnessCompleteV1 : editWitnessCompleteV1)(stages, spaceId, artifactId), { stages });
        } catch (error) {
          if (witness) check(witness.id, false, { stages, error: String(error).slice(0, 500) });
          throw error;
        }
        if (opened) {
          haltOnFailure();
          const presence = await bothPresent();
          check("presence 2/2 before the opened checks", presence !== null, presence);
          const pictures: string[] = [], missing: string[] = [];
          const capture = async (name: string): Promise<void> => {
            for (const session of [A, B]) {
              const file = `${kind.kindId}-${name}-${session.human.label}.png`;
              await session.page.screenshot({ path: join(outDir, file) }).then(() => pictures.push(file), error => missing.push(`${file}: ${String(error).slice(0, 200)}`));
            }
          };
          const aOwner = openedUiOwnerV1(A.page, options.signal), bOwner = openedUiOwnerV1(B.page, options.signal);
          const context = presence === null ? null : { spaceId, documentId: artifactId, locale: options.locale, signal: options.signal, a: aOwner.ui, b: bOwner.ui, reload, capture };
          let checks;
          try { checks = await runOpenedChecksV1(opened, context, options.signal); }
          finally { await Promise.all([aOwner.finish(), bOwner.finish()]); }
          const receipts: OpenedPhaseCheckV1[] = checks.map(result => ({ ...result, phase: "editor", spaceId, documentId: artifactId, expectedActors: { a: "editor", b: "editor" } }));
          let recorded = 0;
          const record = (): void => {
            for (const result of receipts.slice(recorded)) check(openedCheckNameV1(result.id), result.status === "passed" && result.evidence.some(value => value.trim().length > 0), result);
            recorded = receipts.length;
            flush();
            haltOnFailure();
          };
          record();
          if (opened.viewer) {
            const viewerA = openedUiOwnerV1(A.page, options.signal), viewerB = openedUiOwnerV1(B.page, options.signal);
            let switched = false;
            try {
              if (presence === null) throw Error("Viewer phase requires both peers");
              await viewerB.ui.press('[id="playground.navbar.roles.viewer"]', "Enter");
              switched = true;
              const attrs = ["data-surface-role", "data-surface-space-id", "data-surface-document-id", "data-surface-session-instance-id", "data-surface-window-id"];
              const scope = (body: Awaited<ReturnType<typeof viewerB.ui.observe>>[number]) => ({ visible: body.visible, role: body.attributes["data-surface-role"] ?? "", space: body.attributes["data-surface-space-id"] ?? "", document: body.attributes["data-surface-document-id"] ?? "", instance: body.attributes["data-surface-session-instance-id"] ?? "", window: body.attributes["data-surface-window-id"] ?? "" });
              const bound = await until(async () => {
                options.signal.throwIfAborted();
                const [aBodies, bBodies, aStatus, bStatus] = await Promise.all([viewerA.ui.observe("[data-surface-role]", attrs, false), viewerB.ui.observe("[data-surface-role]", attrs, false), readStatus(A.page), readStatus(B.page)]);
                return aStatus.peers.length === 2 && bStatus.peers.length === 2 && openedViewerScopeV1(aBodies.map(scope), bBodies.map(scope), spaceId, artifactId) ? { aBodies, bBodies, aPeers: aStatus.peerLabels, bPeers: bStatus.peerLabels } : null;
              }, 45_000);
              check("viewer surface scope observed", bound !== null, { spaceId, documentId: artifactId, actor: "B", surface: "viewer", bound });
              const context = bound === null ? null : { spaceId, documentId: artifactId, locale: options.locale, signal: options.signal, a: viewerA.ui, b: viewerB.ui, reload, capture };
              const observed = await runOpenedChecksV1(opened.viewer, context, options.signal);
              receipts.push(...observed.map(result => ({ ...result, phase: "viewer" as const, spaceId, documentId: artifactId, expectedActors: { a: "editor" as const, b: "viewer" as const } })));
            } catch (error) {
              receipts.push(...opened.viewer.required.map(id => ({ id, phase: "viewer" as const, spaceId, documentId: artifactId, expectedActors: { a: "editor" as const, b: "viewer" as const }, status: "unexecuted" as const, evidence: [String(error).slice(0, 500)] })));
            } finally {
              try {
                if (switched && !options.signal.aborted) {
                  await viewerB.ui.press('[id="playground.navbar.roles.editor"]', "Enter");
                  const restored = await until(async () => {
                    options.signal.throwIfAborted();
                    const bodies = await viewerB.ui.observe('[data-surface-role="editor"]', ["data-surface-space-id", "data-surface-document-id"], false);
                    return bodies.some(body => body.visible && body.attributes["data-surface-space-id"] === spaceId && body.attributes["data-surface-document-id"] === artifactId) ? true : null;
                  }, 45_000);
                  if (restored === null) throw Error("Editor surface was not restored");
                }
              }
              finally { await Promise.all([viewerA.finish(), viewerB.finish()]); }
            }
            record();
          }
          if (opened.cold) {
            try {
              options.signal.throwIfAborted();
              const old = B;
              await old.context.close();
              options.signal.throwIfAborted();
              const fresh = await openSessions(browser, [old.url], [old.human], browserLocale);
              B = fresh[0]!;
              for (const line of old.lines) B.lines.push(line);
              sessions[1] = B;
              let abortClose: Promise<void> | null = null;
              const closeOnAbort = () => { abortClose ??= B.context.close().catch(() => undefined); };
              options.signal.addEventListener("abort", closeOnAbort, { once: true });
              if (options.signal.aborted) closeOnAbort();
              try {
                options.signal.throwIfAborted();
                if (B.context === old.context) throw Error("Cold profile was reused");
                await boot(B);
                await signIn(B);
                await settleHome(B);
                await openSpace(B, spaceId, report.misses);
                await waitRow(B.page, "artifact", artifactId, 90_000);
                await clickRowAction(B.page, "artifact", artifactId, /^(open|öffnen)\b/iu);
                await awaitMounted(B, options.mountBudgetMs);
                const peers = await until(async () => { options.signal.throwIfAborted(); const [a, b] = await Promise.all([readStatus(A.page), readStatus(B.page)]); return a.peers.length === 2 && b.peers.length === 2 ? true : null; }, 45_000);
                const coldA = openedUiOwnerV1(A.page, options.signal), coldB = openedUiOwnerV1(B.page, options.signal);
                try {
                  const attrs = ["data-surface-role", "data-surface-space-id", "data-surface-document-id", "data-surface-session-instance-id", "data-surface-window-id"];
                  const bound = await until(async () => {
                    options.signal.throwIfAborted();
                    const [aBodies, bBodies] = await Promise.all([coldA.ui.observe("[data-surface-role]", attrs, false), coldB.ui.observe("[data-surface-role]", attrs, false)]);
                    const scope = (body: typeof aBodies[number]) => ({ visible: body.visible, role: body.attributes["data-surface-role"] ?? "", space: body.attributes["data-surface-space-id"] ?? "", document: body.attributes["data-surface-document-id"] ?? "", instance: body.attributes["data-surface-session-instance-id"] ?? "", window: body.attributes["data-surface-window-id"] ?? "" });
                    return openedEditorsScopeV1(aBodies.map(scope), bBodies.map(scope), spaceId, artifactId) ? { aBodies, bBodies } : null;
                  }, 15_000);
                  const ready = peers !== null && old.page.isClosed() && B.context !== old.context && bound !== null;
                  check("cold profile reopened", ready, { actor: "B", spaceId, documentId: artifactId, previousPageClosed: old.page.isClosed(), peers: peers !== null, bound });
                  const context = ready ? { spaceId, documentId: artifactId, locale: options.locale, signal: options.signal, a: coldA.ui, b: coldB.ui, reload, capture } : null;
                  const observed = await runOpenedChecksV1(opened.cold, context, options.signal);
                  receipts.push(...observed.map(result => ({ ...result, phase: "cold" as const, spaceId, documentId: artifactId, expectedActors: { a: "editor" as const, b: "editor" as const } })));
                } finally { await Promise.all([coldA.finish(), coldB.finish()]); }
              } finally { options.signal.removeEventListener("abort", closeOnAbort); if (abortClose !== null) await abortClose; }
            } catch (error) {
              receipts.push(...opened.cold.required.map(id => ({ id, phase: "cold" as const, spaceId, documentId: artifactId, expectedActors: { a: "editor" as const, b: "editor" as const }, status: "unexecuted" as const, evidence: [String(error).slice(0, 500)] })));
            }
          }
          record();
          check("pictures saved", missing.length === 0, { pictures, missing });
          const required = [...opened.required.map(id => ({ id, phase: "editor" as const })), ...(opened.viewer?.required ?? []).map(id => ({ id, phase: "viewer" as const })), ...(opened.cold?.required ?? []).map(id => ({ id, phase: "cold" as const }))];
          check(OPENED_CHECKS_COMPLETE_V1, opened.viewer || opened.cold ? openedPhasesPassV1(required, receipts, spaceId, artifactId) : openedChecksPassV1(opened.required, checks), { required: required.length, observed: receipts.length });
          options.signal.throwIfAborted();
        }
      } catch (error) {
        if (opened) {
          const required = [...opened.required, ...(opened.viewer?.required ?? []), ...(opened.cold?.required ?? [])];
          const observed = required.filter(id => openedCheckNameV1(id) in row.checks).length;
          for (const id of required) if (!(openedCheckNameV1(id) in row.checks)) check(openedCheckNameV1(id), false, { status: "unexecuted", evidence: [String(error).slice(0, 500)] });
          if (!(OPENED_CHECKS_COMPLETE_V1 in row.checks)) check(OPENED_CHECKS_COMPLETE_V1, false, { required: required.length, observed });
        }
        check("journey", false, String(error instanceof Error ? error.message : error).slice(0, 600));
        await shot(A, `${kind.kindId}-fail`);
        await shot(B, `${kind.kindId}-fail`);
      }
      row.faults = { A: faultsSince(A, cursors[0]), B: faultsSince(B, cursors[1]) };
      row.pass = Object.values(row.checks).every((entry) => entry.pass) && Object.keys(row.checks).length >= JOURNEYS[options.journey].checks && requiredJourneyChecksPass(JOURNEYS[options.journey].required??[],row.checks,duplicateChecks);
      report.rows.push(row);
      flush();
      log(`${index + 1}/${kinds.length} ${row.pass ? "PASS" : "FAIL"} ${kind.kindId} (${Object.values(row.checks).filter((entry) => entry.pass).length}/${Object.keys(row.checks).length} checks, faults A ${row.faults.A.length} B ${row.faults.B.length})`);
    }
  } catch (error) {
    report.fatal = String(error instanceof Error ? (error.stack ?? error.message) : error).slice(0, 1200);
    log(`FATAL ${report.fatal}`);
    await shot(A, "run-fail");
    await shot(B, "run-fail");
  } finally {
    report.finishedAt = new Date().toISOString();
    flush();
    await browser.close();
  }
  return report;
}

function flagValue(segments: readonly string[], flag: string): string | undefined {
  const index = segments.indexOf(flag);
  const value = index >= 0 ? segments[index + 1] : undefined;
  return value === undefined || value.startsWith("--") ? undefined : value;
}

/** 🔑️ The local development hub's two credential users (`dev hub --test-people`), the ones every hub gate signs in as by default. */
const DEVELOPMENT_HUMANS = DEV_HUB_TEST_PEOPLE_V1;

/** 🔑️ The two humans: `SEMIO_TWO_HUMAN_USER{1,2}_{EMAIL,PASSWORD}` (what the goal gate hands over), else a non-empty
 * `--users` JSON file `{"users":[{"email","password"},…]}`, else the development hub's two users. Never an argument. */
function readHumans(segments: readonly string[]): readonly [Human, Human] {
  const fromEnv = [1, 2].map((index) => ({ label: `user${index}`, email: process.env[`SEMIO_TWO_HUMAN_USER${index}_EMAIL`] ?? "", password: process.env[`SEMIO_TWO_HUMAN_USER${index}_PASSWORD`] ?? "" }));
  if (fromEnv.every((human) => human.email && human.password)) return fromEnv as unknown as readonly [Human, Human];
  const file = flagValue(segments, "--users");
  if (!file) return DEVELOPMENT_HUMANS;
  const users = (JSON.parse(readFileSync(resolve(file), "utf8")) as { users?: { email: string; password: string }[] }).users ?? [];
  if (users.length < 2) throw new Error(`--users ${file} must list two users`);
  return [{ label: "user1", ...users[0]! }, { label: "user2", ...users[1]! }];
}

/** 🔐️ Declares explicit local-development human selection. */
export const TWO_HUMAN_LOCAL_IDENTITY_CONTRACT_V1=1;
/** 🧊️ Declares that this helper accepts retained child custody for its source roots. */
export const TWO_HUMAN_RETAINED_ROOTS_CONTRACT_V1=1;
/** 🤝️ Declares that this helper uses an already held joined listener. */
export const TWO_HUMAN_RETAINED_JOINED_SESSION_CONTRACT_V1=1;
/** 🧷 Runs the browser while its issuing child and exact source overlay remain held. */
export async function runRetainedTwoHumanCliV1(invocation:ScriptInvocation,custody:RetainedHubChildCustodyV1,output:string,segments:readonly string[],joined:Readonly<{origin:string;signal:AbortSignal}>):Promise<void>{
 checkScriptInvocation(invocation);const held=requireRetainedHubChildCustodyV1(custody,invocation),authority=readNativeCallerAuthorityV1(invocation.capabilities);
 const roots=retainedTwoHumanRootsV1({workspace:held.workspace,source:held.sourceRoot,renderer:held.overlay,output});
 if(!sameCallerCheckoutV1(authority.original,held.workspace))throw Error("Original browser workspace required");
 const url=new URL(joined.origin);if(url.protocol!=="http:"||url.hostname!=="127.0.0.1"||!url.port||url.origin!==joined.origin||url.username||url.password||url.pathname!=="/"||url.search||url.hash||!(joined.signal instanceof AbortSignal)||flagValue(segments,"--serve")!==joined.origin||flagValue(segments,"--serve-b")!==undefined)throw Error("Exact joined renderer origin required");joined.signal.throwIfAborted();
 const requested=flagValue(segments,"--out");if(requested!==undefined&&resolve(requested)!==roots.output)throw Error("Exact retained browser output required");
 const modulePath=flagValue(segments,"--edit-witness-module");if(modulePath===undefined)throw Error("Retained Process witness required");retainedTwoHumanWitnessV1(roots.source,modulePath);const witness=await requireRetainedProcessRuntimeEntryV1(invocation,custody,retainedProcessWitnessEntryV1(modulePath));
 const recheck=async()=>{joined.signal.throwIfAborted();const current=requireRetainedHubChildCustodyV1(custody,invocation);if(current.workspace!==held.workspace||current.overlay!==held.overlay||current.sourceRoot!==held.sourceRoot||current.digest!==held.digest)throw Error("Retained browser custody changed");const actual=retainedTwoHumanRootsV1({workspace:held.workspace,source:held.sourceRoot,renderer:held.overlay,output});if(Object.keys(roots).some(key=>roots[key as keyof RetainedTwoHumanRootsV1]!==actual[key as keyof RetainedTwoHumanRootsV1]))throw Error("Retained browser roots changed");};
 await runTwoHumanCliWithRootsV1(invocation,held.workspace,roots.output,segments,undefined,true,{roots,recheck,joined,witness});
}

/** 🚪️ `verify two-human --hub <url> --serve <url> [--serve-b <url>] [--journey edit|viewer|cross-undo|reconnect] [--locale en|de] [--kinds <kindId,…>]
 * [--space <id>] [--tag <t>] [--out <dir>] [--admin-capability <file>] [--users <json>] [--max-create-to-mounted-ms <n>]
 * [--max-open-to-mounted-ms <n>] [--mount-budget-ms <n>]` — runs the journey (a creation or an open waits up to
 * `--mount-budget-ms`, default 15 min, for the document to mount; the latency bounds judge it), writes `report.json`,
 * `console.txt`, the pictures the opened checks take and failure screenshots under `<out>/<tag>/`, publishes the acceptance record, exits non-zero unless every
 * kind passes. */
export async function runTwoHumanCli(invocation: ScriptInvocation, repoRoot: string, defaultOutDir: string, segments: readonly string[], opened?: OpenedArtifactChecksV1, localDevelopmentHumans = false): Promise<void> {
  return runTwoHumanCliWithRootsV1(invocation,repoRoot,defaultOutDir,segments,opened,localDevelopmentHumans);
}
async function runTwoHumanCliWithRootsV1(invocation: ScriptInvocation, repoRoot: string, defaultOutDir: string, segments: readonly string[], opened?: OpenedArtifactChecksV1, localDevelopmentHumans = false, retained?:Readonly<{roots:RetainedTwoHumanRootsV1;recheck:()=>Promise<void>;joined:Readonly<{origin:string;signal:AbortSignal}>;witness:string}>): Promise<void> {
  checkScriptInvocation(invocation);
  invocation.control.signal.throwIfAborted();
  const hub = flagValue(segments, "--hub");
  const serve = flagValue(segments, "--serve");
  if (!hub || !serve) throw new Error("usage: verify two-human --hub <url> --serve <url> [--serve-b <url>] [--journey edit|viewer|cross-undo|reconnect] [--locale en|de] [--kinds …] [--space <id>] [--tag <t>] [--out <dir>] [--admin-capability <file>] [--users <json>]");
  const modulePath = flagValue(segments, "--edit-witness-module");
  if (segments.includes("--edit-witness-module") && modulePath === undefined) throw Error("--edit-witness-module requires a module path");
  const journey = flagValue(segments, "--journey") ?? "edit";
  const exportName = journey === "reconnect" ? "createReconnectWitness" : "createEditWitness";
  const createWitness = modulePath === undefined ? undefined : (await import(pathToFileURL(retained ? retained.witness : resolve(repoRoot, modulePath)).href))[exportName] as (() => EditWitnessV1);
  if (modulePath !== undefined && typeof createWitness !== "function") throw Error(`Witness module must export ${exportName}`);
  if (!(journey in JOURNEYS)) throw new Error(`verify two-human: unknown --journey ${journey} (${Object.keys(JOURNEYS).join("|")})`);
  const { check } = JOURNEYS[journey as TwoHumanJourney];
  const locale = flagValue(segments, "--locale") === "de" ? "de" : "en";
  const tag = flagValue(segments, "--tag") ?? `${check}-${locale}`;
  const startedAt = new Date();
  const serveB = flagValue(segments, "--serve-b") ?? serve;
  const hubUrl = hub.replace(/\/$/u, "");
  const served = (url: string, run: (baseUrl: string) => Promise<void>): Promise<void> => withDevServe(repoRoot, check, { serveUrl: url, hubUrl, locale, signal: invocation.control.signal, startedAt }, run);
  const body = async (serveUrl: string, serveBUrl: string): Promise<void> => {
    const outDir = resolve(flagValue(segments, "--out") ?? defaultOutDir);
    const report = await runTwoHuman(repoRoot, {
      journey: journey as TwoHumanJourney,
      hub: hubUrl,
      serves: [serveUrl, serveBUrl],
      humans: localDevelopmentHumans ? DEVELOPMENT_HUMANS : readHumans(segments),
      locale,
      kinds: (flagValue(segments, "--kinds") ?? "").split(",").filter(Boolean),
      spaceId: flagValue(segments, "--space") ?? null,
      tag,
      outDir,
      adminCapabilityFile: flagValue(segments, "--admin-capability") ?? null,
      mountBudgetMs: Number(flagValue(segments, "--mount-budget-ms") ?? 900_000),
      signal: invocation.control.signal,
    }, opened, createWitness);
    const passed = report.rows.filter((row) => row.pass).length;
    const total = report.rows.length;
    const failing = report.rows.filter((row) => !row.pass).map((row) => `${row.kindId}: ${Object.entries(row.checks).filter(([, entry]) => !entry.pass).map(([name]) => name).join(", ") || "faults"}`);
    const unreachable = total === 0 && /ERR_CONNECTION_REFUSED|ECONNREFUSED|Unable to connect/u.test(report.fatal ?? "");
    const bound = (flag: string): number | null => (flagValue(segments, flag) === undefined ? null : Number(flagValue(segments, flag)));
    const createBoundMs = bound("--max-create-to-mounted-ms");
    const openBoundMs = bound("--max-open-to-mounted-ms");
    const createTimes = report.rows.map((row) => row.timings?.createToMountedMs).filter((value): value is number => value !== undefined).sort((left, right) => left - right);
    const openTimes = report.rows.map((row) => row.timings?.openRowToMountedMs).filter((value): value is number => value !== undefined).sort((left, right) => left - right);
    const p50 = (values: readonly number[]): number => (values.length ? values[Math.floor((values.length - 1) / 2)]! : -1);
    const slow = report.rows.filter((row) => (createBoundMs !== null && (row.timings?.createToMountedMs ?? 0) > createBoundMs) || (openBoundMs !== null && (row.timings?.openRowToMountedMs ?? 0) > openBoundMs)).map((row) => row.kindId);
    const status = unreachable ? "blocked" : report.fatal || report.cancelled || total === 0 ? "fail" : passed === total && slow.length === 0 ? "pass" : "fail";
    const timesOf = (...names: (keyof KindTimings)[]): number[] => report.rows.flatMap((row) => names.map((name) => row.timings?.[name]).filter((value): value is number => value !== undefined)).sort((left, right) => left - right);
    const seenTimes = timesOf("aEditSeenByBMs", "bEditSeenByAMs");
    const reopenTimes = timesOf("reopenAToMountedMs", "reopenBToMountedMs");
    const latency = { en: `create→mounted p50 ${p50(createTimes)} ms max ${createTimes.at(-1) ?? -1} ms${createBoundMs === null ? "" : ` (bound ${createBoundMs})`}, open→mounted p50 ${p50(openTimes)} ms max ${openTimes.at(-1) ?? -1} ms${openBoundMs === null ? "" : ` (bound ${openBoundMs})`}${slow.length ? `; over bound: ${slow.join(", ")}` : ""}; edit → other human sees p50 ${p50(seenTimes)} ms max ${seenTimes.at(-1) ?? -1} ms; warm reopen p50 ${p50(reopenTimes)} ms max ${reopenTimes.at(-1) ?? -1} ms`, de: `Anlegen→eingebunden p50 ${p50(createTimes)} ms max ${createTimes.at(-1) ?? -1} ms${createBoundMs === null ? "" : ` (Grenze ${createBoundMs})`}, Öffnen→eingebunden p50 ${p50(openTimes)} ms max ${openTimes.at(-1) ?? -1} ms${openBoundMs === null ? "" : ` (Grenze ${openBoundMs})`}${slow.length ? `; über der Grenze: ${slow.join(", ")}` : ""}; Bearbeitung → andere Person sieht sie p50 ${p50(seenTimes)} ms max ${seenTimes.at(-1) ?? -1} ms; warmes Wiederöffnen p50 ${p50(reopenTimes)} ms max ${reopenTimes.at(-1) ?? -1} ms` };
    if(retained)await retained.recheck();
    publishAcceptanceCheckResult(
      repoRoot,
      acceptanceCheckResult({
        check,
        status,
        startedAt,
        measured: { locale, kinds: total, passed, failed: total - passed, routeMisses: report.misses.length, fatal: Boolean(report.fatal), cancelled: Boolean(report.cancelled), createToMountedP50Ms: p50(createTimes), createToMountedMaxMs: createTimes.at(-1) ?? -1, openRowToMountedP50Ms: p50(openTimes), openRowToMountedMaxMs: openTimes.at(-1) ?? -1, createBoundMs: createBoundMs ?? -1, openBoundMs: openBoundMs ?? -1, overBound: slow.length, editSeenByOtherP50Ms: p50(seenTimes), editSeenByOtherMaxMs: seenTimes.at(-1) ?? -1, warmReopenP50Ms: p50(reopenTimes), warmReopenMaxMs: reopenTimes.at(-1) ?? -1 },
        summary: {
          en: `${passed}/${total} kinds pass the two-human ${journey} journey in ${locale}; ${latency.en}${failing.length ? `; failing: ${failing.slice(0, 4).join("; ")}` : ""}${report.fatal ? `; fatal: ${report.fatal.split("\n")[0]!.slice(0, 160)}` : ""}`,
          de: `${passed}/${total} Arten bestehen den Zwei-Personen-Weg (${journey}) in ${locale}; ${latency.de}${failing.length ? `; fehlgeschlagen: ${failing.slice(0, 4).join("; ")}` : ""}${report.fatal ? `; Abbruch: ${report.fatal.split("\n")[0]!.slice(0, 160)}` : ""}`,
        },
        evidence: [join(outDir, tag, "report.json")],
      }),
    );
    console.log(`[two-human] === ${tag}: PASS ${passed}/${total} → ${join(outDir, tag)} ===`);
    if (status !== "pass") process.exitCode = 1;
  };
  await withAcceptanceRecord(repoRoot, check, async () => {
    await withPreparedBrowserV1(invocation, current => prepareRepositoryBrowserV1(repoRoot, current), async () => {
      if(retained){await retained.recheck();await body(retained.joined.origin+"/",retained.joined.origin+"/");await retained.recheck();}
      else if (opened) await body(serve, serveB);
      else await served(serve, (serveUrl) => (serveB === serve ? body(serveUrl, serveUrl) : served(serveB, (serveBUrl) => body(serveUrl, serveBUrl))));
    });
  });
}
//#endregion 🔖️TwoHuman
