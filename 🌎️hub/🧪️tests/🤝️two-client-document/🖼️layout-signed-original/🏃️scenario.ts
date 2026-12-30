import { randomBytes } from "node:crypto";
import { join } from "node:path";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { launchSignedNativeAuthorV1, withSignedNativeLaunchesV1 } from "./🪪️native-author/🟦️.ts";
import assert from "node:assert/strict";
import { requireIssuedResourceControlInvocationV1, withRequestedIssuedResourceControlV1, type IssuedScriptInvocationV1 } from "@semio-tech/process/routing";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import type { SignedLayoutBrowserAuthorV1 } from "./🪪️browser-author/🟦️.ts";
import { issueLocalCredential } from "../../../🚀️local-bootstrap/🔐️credential-issuance/🟦️.ts";
import { bindSignedLayoutBrowserAuthorV1 } from "./🪪️browser-author/🟦️.ts";
import { cadSessionActorMatchesV1 } from "../📐️cad-authenticated-root/🧬️session/🟦️.ts";
import { cadCreationReplayMatchesV1 } from "../📐️cad-authenticated-root/🧬️creation/🟦️.ts";
import { cadForeignExchangeRefusedV1 } from "../📐️cad-authenticated-root/🧬️exchange/🟦️.ts";
import { directoryCommandRequestJson, sealDirectoryCommandRequestV1 } from "@semio-tech/framework/directory/io/text";
import { readFileSync } from "node:fs";
import { scriptInvocationEnvironment } from "@semio-tech/process/routing";
import { captureOwnedCommandResultV1 } from "@semio-tech/process/owned-execution";
import { parseDocumentOpenPlanV1 } from "@semio-tech/framework-os/modules/directory/schema/document-open";
import { parseSpaceArtifactCreationStatusJsonV1 } from "@semio-tech/framework-os/modules/directory/io/text/space-artifact-creation-v1";
import { sealSpaceArtifactCreateV1 } from "@semio-tech/framework-os/modules/directory/schema/space-artifact-creation-v1";
import { encodePackValue, packUInt, parseDocumentSocketGrantReceiptV1 } from "@semio-tech/framework-os";
import { encodeClientFrame, decodeServerFrame } from "@semio-tech/framework-replication";
import { withBuiltLocalHubHostV1, withLocalHubHostTaskV1, startLocalHub, finishLocalHub, waitForReadiness, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS } from "../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { withPublishedIsolatedTrustedCatalogV1 } from "../../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { trustedBootstrapRecordReceipt } from "../../../🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts";
import { trustedBootstrapExecutionProtocol } from "../../../🏗️bootstrap/🧾️provenance/🧮️bootstrap-claims/🟦️.ts";
import { prepareScenarioHarness, prepareSocketHelpers } from "../🧰️scenario-harness/🟦️.ts";
import type { Holder } from "../🧰️scenario-harness/📐️scenario-types/🟦️.ts";
const accounts = [
  { email: "layout-original-a@example.org", password: "layout original author password a", display: "Layout Original A" },
  { email: "layout-original-b@example.org", password: "layout original author password b", display: "Layout Original B" },
] as const;
const browserProfile = {
  profileId: "layout-original-browser",
  subject: "layout-original-browser-author",
  displayName: "Layout Original Browser",
  allowedClientClasses: ["react-relay"] as const,
};

const nativeProfile = { profileId:"layout-original-native", subject:"layout-original-native-author", displayName:"Layout Native Author", allowedClientClasses:["native"] as const };

type HostContext = Parameters<Parameters<typeof withLocalHubHostTaskV1>[2]>[0];
type DocumentPlan = ReturnType<typeof parseDocumentOpenPlanV1>;
export type SignedLayoutContinuationV1 = (scope: Readonly<{ control: HostContext["control"]; diagnosticsRoot: string; origin: string; spaceId: string; documentId: string; browserAuthor: SignedLayoutBrowserAuthorV1; plan: DocumentPlan; actorId: string }>) => Promise<void>;
export type SignedLayoutHubReadyV1 = (scope: Readonly<{ control: ResourceLeaseControl; origin: string }>) => undefined;
export type SignedLayoutDisposableScopeV1 = Readonly<Parameters<SignedLayoutContinuationV1>[0] & { disposable: true }>;
export type SignedLayoutDisposableContinuationV1 = (scope: SignedLayoutDisposableScopeV1) => Promise<void>;
export type SignedLayoutNativeContinuationV1 = (scope:Readonly<{control:ResourceLeaseControl;origin:string;spaceId:string;documentId:string;stateScopeId:string;expectedEditWitness:string;recheckState:()=>Promise<void>;runtime:Readonly<{variant:string;profile:string;componentSha256:string;binarySha256:string;sourceCutSha256:string;provenanceSha256:string;componentSourceCutSha256:string}>;launch:(onSpawn?:(pid:number)=>void,onReceipt?:(pid:number,line:string)=>void)=>Promise<void>}>)=>Promise<void>;
export type SignedLayoutScenarioOptionsV1 = Readonly<{ onReady?: SignedLayoutHubReadyV1; onDisposable?: SignedLayoutDisposableContinuationV1; onNative?:SignedLayoutNativeContinuationV1; nativeTimeoutMs?:number; nativeArtifact?:Readonly<{binarySha256:string;componentSha256:string;sourceCutSha256:string}>; snapshotSourceRoot?: string }>;

/** 📣️ Publishes the ready Hub endpoint without transferring its owned lifetime. */
export function notifySignedLayoutHubReadyV1(control: ResourceLeaseControl, origin: string, onReady: SignedLayoutHubReadyV1): void {
  control.signal.throwIfAborted();
  if (onReady(Object.freeze({ control, origin })) !== undefined) throw Error("Hub ready notification must return synchronously");
}

type SignedLayoutLegacyContinuationV1 = (scope: Readonly<{ invocation: IssuedScriptInvocationV1; context: HostContext; origin: string; spaceId: string; documentId: string; tokenA: string; fetchTimed: (url: string, init?: RequestInit, ms?: number) => Promise<Response> }>) => Promise<void>;

/** 🧭️ Runs the signed Layout scenario within the caller's issued process authority. */
export async function runSignedLayoutOriginalScenarioV1(invocation: IssuedScriptInvocationV1, control: ResourceLeaseControl, continuation?: SignedLayoutContinuationV1, legacy?: SignedLayoutLegacyContinuationV1, options?: SignedLayoutScenarioOptionsV1): Promise<void> {
      requireIssuedResourceControlInvocationV1(control, invocation);
      if(options?.onNative&&(!options.nativeArtifact||!/^[0-9a-f]{64}$/u.test(options.nativeArtifact.binarySha256)||!/^[0-9a-f]{64}$/u.test(options.nativeArtifact.componentSha256)||!/^[0-9a-f]{64}$/u.test(options.nativeArtifact.sourceCutSha256)))throw Error("Exact caller-selected Native artifact required");
      const phase = control;
      return withBuiltLocalHubHostV1(invocation, phase, (host, initial) =>
        withPublishedIsolatedTrustedCatalogV1(host, initial.control, trustedBootstrapSelectPackages("stdio,layout"), (candidate, actual, receipt, published) =>
          withLocalHubHostTaskV1(candidate, actual, async context => {
            const bundle = JSON.parse(readFileSync(receipt.bundlePath, "utf8"));
            const selected = bundle.packages?.find((row: any) => row.pluginId === "layout");
            const profile = bundle.profiles?.find((row: any) => row.id === receipt.profileId && row.generationId === receipt.generationId);
            const targets = profile?.openTargets?.filter((row: any) => row.package?.pluginId === "layout" && row.target?.role === "editor") ?? [];
            assert.strictEqual(selected?.packageId, "semio:layout");
            assert.strictEqual(targets.length, 1);
            const target = targets[0].target;
            assert.strictEqual(target.artifactKind, "2d.layout");
            assert.strictEqual(target.artifactSchema, "layout.layout");
            assert.deepStrictEqual(target.parentDialect, { artifactKind: "s.layout.layout", standard: "1", subset: "*" });
            assert.strictEqual(published.generationId, receipt.generationId);
            assert.strictEqual(published.bundleSha256, receipt.bundleSha256);
            for (const account of accounts) {
              const result = await captureOwnedCommandResultV1(context.binaryPath, ["credential", "set", "--email", account.email, "--display-name", account.display], context.root, { control: context.control, env: scriptInvocationEnvironment(invocation, { ...context.environment, OS_HUB_DATA: context.dataRoot, OS_HUB_STORAGE_BACKEND: "sqlite", OS_HUB_DIRECTORY_BACKEND: "sqlite" }), input: { version: 1, text: account.password }, output: { maximumBytes: 65536, maximumLines: 128 } });
              if (result.status !== 0 || result.signal !== null) throw Error("Signed Layout credential setup failed");
            }
            const profiles = accounts.map((account, index) => ({ profileId: `layout-original-${index}`, subject: `cad-author-${index}`, displayName: account.display, allowedClientClasses: ["native", "mcp"] as const }));
            const run = await startLocalHub(candidate, [...profiles, browserProfile, ...(options?.onNative?[nativeProfile]:[])], { capture: true, credentialSignIn: true });
            try {
              const readiness = await waitForReadiness(run, false, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
              assert.strictEqual(readiness.artifactAuthority?.ready, true);
              assert.strictEqual(readiness.features?.openPlan, true);
              assert.strictEqual(readiness.features?.openPlanExchange, true);
              const origin = `http://127.0.0.1:${run.port}`;
              if (options?.onReady) notifySignedLayoutHubReadyV1(control, origin, options.onReady);
              const { signIn, cmd, fetchTimed } = await prepareScenarioHarness({ waitReady: async () => readiness, run, origin, context, directoryCommandRequestJson, sealDirectoryCommandRequestV1 });
              const tokenA = await signIn(accounts[0].email, accounts[0].password, "cad-device-a");
              const tokenB = await signIn(accounts[1].email, accounts[1].password, "cad-device-b");
              assert.ok(tokenA !== tokenB, "isolated sessions must be distinct");
              const created = await cmd(tokenA, { kind: "create-space", name: "Isolated Layout original", spaceKind: "studio", visibility: "private" });
              assert.strictEqual(created.status, 202);
              const spaceId = created.json?.events?.find((row: any) => row.body?.kind === "space.created")?.body?.spaceId;
              assert.strictEqual(typeof spaceId, "string");
              assert.strictEqual((await cmd(tokenA, { kind: "upsert-member", spaceId, email: accounts[1].email, role: "author" })).status, 202);
              const browserAuthor = await bindSignedLayoutBrowserAuthorV1(spaceId, {
                issue: async sequence => (await issueLocalCredential(run, browserProfile.profileId, "react-relay", sequence)).capability,
                readSession: async token => {
                  const response = await fetchTimed(`${origin}/auth/sessions/me`, { headers: { authorization: `Bearer ${token}` } });
                  return { status: response.status, body: await response.text() };
                },
                grantAuthor: email => cmd(tokenA, { kind: "upsert-member", spaceId, email, role: "author" }),
              });
              const route = `/spaces/${encodeURIComponent(spaceId)}/artifact-creations`;
              const headers = { authorization: `Bearer ${tokenA}`, "content-type": "application/json" };
              const catalogResponse = await fetchTimed(`${origin}${route}`, { headers });
              assert.strictEqual(catalogResponse.status, 200);
              const catalog = await catalogResponse.json();
              assert.strictEqual(catalog.catalogGenerationId, receipt.generationId);
              assert.strictEqual(catalog.kinds.some((row: any) => row.kindId === target.artifactKind && row.schema === target.artifactSchema && JSON.stringify(row.dialect) === JSON.stringify(target.parentDialect)), true);
              const createLayoutDocument = async (name: string) => {
                const request = sealSpaceArtifactCreateV1({ requestId: randomBytes(16).toString("hex"), expectedCatalogGenerationId: receipt.generationId, kindId: target.artifactKind, name });
                const accepted = await fetchTimed(`${origin}${route}`, { method: "POST", headers, body: JSON.stringify(request) });
                assert.ok(([200, 202]).includes(accepted.status));
                let creation = parseSpaceArtifactCreationStatusJsonV1(await accepted.text());
                const deadline = Date.now() + 300_000;
                for (;;) {
                  assert.strictEqual(creation.requestId, request.requestId);
                  assert.strictEqual(creation.spaceId, spaceId);
                  assert.strictEqual(creation.catalogGenerationId, receipt.generationId);
                  if (creation.phase === "ready") break;
                  if (!["accepted", "preparing", "indeterminate"].includes(creation.phase) || Date.now() >= deadline) throw Error(`Layout root creation ended ${creation.phase}`);
                  await new Promise(resolve => setTimeout(resolve, 250));
                  const response = await fetchTimed(`${origin}${route}/${request.requestId}`, { headers });
                  assert.ok(([200, 202]).includes(response.status));
                  creation = parseSpaceArtifactCreationStatusJsonV1(await response.text());
                }
                const replayResponse = await fetchTimed(`${origin}${route}`, { method: "POST", headers, body: JSON.stringify(request) });
                assert.strictEqual(replayResponse.status, 200);
                const replay = parseSpaceArtifactCreationStatusJsonV1(await replayResponse.text());
                const peerRead = await fetchTimed(`${origin}${route}/${request.requestId}`, { headers: { authorization: `Bearer ${tokenB}` } });
                assert.strictEqual(cadCreationReplayMatchesV1(creation, replay, peerRead.status), true);
                return creation;
              };
              const creation = await createLayoutDocument("Isolated Layout original");
              const originalPath = options?.onNative ? "native-original-" + randomBytes(16).toString("hex") + ".png" : "fixture.png";
              const ready = creation.ready!;
              assert.match(ready.artifactId, /^artifact-[0-9a-f]{32}$/u);
              assert.strictEqual(ready.kindId, target.artifactKind);
              assert.strictEqual(ready.artifactSchema, target.artifactSchema);
              assert.deepStrictEqual(ready.parentDialect, target.parentDialect);
              const documentId = ready.artifactId;
              const openPlan = async (token: string, index: number, clientId: string, chosenDocumentId = documentId, chosenReady = ready) => {
                const auth = { authorization: `Bearer ${token}`, "content-type": "application/json" };
                const base = `${origin}/spaces/${encodeURIComponent(spaceId)}/documents/${encodeURIComponent(chosenDocumentId)}`;
                const response = await fetchTimed(`${base}/open-plan`, { method: "POST", headers: auth, body: JSON.stringify({ schema: "semio.hub.document-open-intent/v1", version: 1, scope: { spaceId, documentId: chosenDocumentId }, requestedSurfaceId: target.surfaceId, clientInstanceId: clientId }) });
                assert.strictEqual(response.status, 200);
                const plan = parseDocumentOpenPlanV1(await response.json(), Date.now());
                assert.deepStrictEqual(plan.scope, { spaceId, documentId: chosenDocumentId });
                assert.strictEqual(plan.catalog.generationId, receipt.generationId);
                assert.deepStrictEqual(plan.package, { pluginId: selected.pluginId, packageId: selected.packageId, version: selected.version, componentSha256: selected.component.sha256, componentBlake3: selected.component.blake3, descriptorByteSha256: selected.descriptor.sha256, executionProtocol: trustedBootstrapExecutionProtocol(selected.executionProtocol), componentReceipt: trustedBootstrapRecordReceipt(selected) });
                assert.deepStrictEqual(plan.artifact, { kind: target.artifactKind, schema: target.artifactSchema, packSchemaHash: target.packSchemaHash });
                assert.deepStrictEqual(plan.parentDialect, chosenReady.parentDialect);
                assert.strictEqual(plan.surface.surfaceId, target.surfaceId);
                assert.strictEqual(plan.checkpoint.descriptorDigestV1, plan.descriptorDigestV1);
                assert.strictEqual(plan.checkpoint.baselineFrontier.documentId, chosenDocumentId);
                const exchangeBody = JSON.stringify({ schema: "semio.hub.document-plan-socket-grant-intent/v1", version: 1, planReceipt: plan.receipt });
                const foreign = index === 0 ? await fetchTimed(`${base}/socket-grants`, { method: "POST", headers: { authorization: `Bearer ${tokenB}`, "content-type": "application/json" }, body: exchangeBody }) : undefined;
                const grantResponse = await fetchTimed(`${base}/socket-grants`, { method: "POST", headers: auth, body: exchangeBody });
                if (foreign !== undefined) assert.strictEqual(cadForeignExchangeRefusedV1(foreign.status, grantResponse.status), true);
                assert.strictEqual(grantResponse.status, 200);
                const grant = parseDocumentSocketGrantReceiptV1(await grantResponse.json());
                return { plan, grant, token, index, clientId };
              };
              const plans = await Promise.all([tokenA, tokenB].map((token, index) => openPlan(token, index, `layout-original-${index}`)));
              const browserPlan = await openPlan(browserAuthor.token, 2, browserProfile.profileId);
              assert.strictEqual(browserPlan.plan.descriptorDigestV1, plans[0]!.plan.descriptorDigestV1);
              assert.notStrictEqual(browserPlan.grant.actorId, plans[0]!.grant.actorId);
              assert.notStrictEqual(browserPlan.grant.actorId, plans[1]!.grant.actorId);
              assert.strictEqual(plans[0]!.plan.descriptorDigestV1, plans[1]!.plan.descriptorDigestV1);
              assert.deepStrictEqual(plans[0]!.plan.checkpoint, plans[1]!.plan.checkpoint);
              assert.notStrictEqual(plans[0]!.grant.actorId, plans[1]!.grant.actorId);
              const scenario = { directoryTimings: { spaceListMs: 0, directoryPageMs: [] as number[] }, spaceId, documentId, surfaceId: target.surfaceId, artifactSchema: target.artifactSchema, packSchemaHashHex: target.packSchemaHash, hubOutput: () => "[Hub output withheld]" };
              const { openSocket, waitFrame } = prepareSocketHelpers({ scenario, run, fetchTimed, origin, parseDocumentSocketGrantReceiptV1, wsOrigin: `ws://127.0.0.1:${run.port}`, decodeServerFrame, encodeClientFrame });
              const sockets: Holder[] = [];
              try {
                for (const { plan, grant, token, index } of plans) sockets.push(await openSocket({ label: `layout-original-${index}`, token, actor: grant.actorId, surfaceId: plan.surface.surfaceId, artifactSchema: plan.artifact.schema, packSchemaHashHex: plan.artifact.packSchemaHash, wsUrl: `ws://127.0.0.1:${run.port}/scopes/${encodeURIComponent(`${spaceId}/${documentId}`)}/document/ws?surface=${encodeURIComponent(plan.surface.surfaceId)}`, protocols: ["semio.session.v1", token] }));
                for (const [index, socket] of sockets.entries()) {
                  const session = await waitFrame(socket, frame => "Session" in frame, "Layout root Session");
                  assert.strictEqual(cadSessionActorMatchesV1(session, plans[index]!.grant.actorId), true);
                }
                assert.notStrictEqual(sockets[0]!.actor, sockets[1]!.actor);
                const editor = sockets[0]!;
                const bytes = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAAALElEQVR4nGMQvPfqPzJ+zt+FggnJMwwDA0jVgC4/HAwY+FgYeAMGPhYG3AAAyxWrn1b0aZIAAAAASUVORK5CYII=", "base64");
                const requestId = 1;
                editor.socket.send(encodeClientFrame({ OriginalUploadOpen: { request_id: requestId, frontier: editor.welcome!.server_frontier, length: bytes.length, media_type: "image/png" } }, "command"));
                await waitFrame(editor, frame => "OriginalUploadOpened" in frame && frame.OriginalUploadOpened.request_id === requestId, "original upload opened", 120_000);
                editor.socket.send(encodeClientFrame({ OriginalUploadPage: { request_id: requestId, offset: 0, bytes: Array.from(bytes) } }, "command"));
                await waitFrame(editor, frame => "OriginalUploadAccepted" in frame && frame.OriginalUploadAccepted.request_id === requestId && frame.OriginalUploadAccepted.next_offset === bytes.length, "original page accepted", 120_000);
                editor.socket.send(encodeClientFrame({ OriginalUploadCommit: { request_id: requestId } }, "command"));
                const committed = await waitFrame(editor, frame => "OriginalUploadCommitted" in frame && frame.OriginalUploadCommitted.request_id === requestId, "original upload committed", 120_000);
                if (!("OriginalUploadCommitted" in committed)) throw Error("missing original receipt");
                assert.strictEqual(committed.OriginalUploadCommitted.length, bytes.length);
                assert.strictEqual(Buffer.from(committed.OriginalUploadCommitted.hash).toString("hex"), "ca34dee6d9dfd56b41b755c97cbed748e508266384fdd948caa77ce1addee407");
                const address = `blake3:${Buffer.from(committed.OriginalUploadCommitted.hash).toString("hex")}`;
                const linkId = "layout-signed-original-link";
                const link = { id: linkId, path: originalPath, hash: address, width: packUInt(16n), height: packUInt(16n), dpi: packUInt(72n), colorProfile: null, state: null, proxyDataUrl: null };
                const create = [1, 14, ...encodePackValue({ link, index: null })];
                const remove = [1, 15, ...encodePackValue({ id: linkId })];
                const varint = (value: number) => { const out = []; do { const byte = value & 127; value = Math.floor(value / 128); out.push(byte | (value ? 128 : 0)); } while (value); return out; };
                const inverse = [1, ...varint(remove.length), ...remove];
                editor.socket.send(encodeClientFrame({ Commands: { batch_id: 101, envelopes: [{ mutation_id: "layout-signed-original-create-link", document_id: documentId, actor: editor.actor, dependencies: [], observed: null, target: [linkId], diff: { schema: "layout.layout.operation", payload: create }, inverse: { schema: "layout.layout.operation.inverse", payload: inverse }, timestamp: { actor: 1, physical_ms: Date.now(), logical: 0 }, transaction: null, verb: null, line: null }] } }, "command"));
                const ack = await waitFrame(editor, frame => "Ack" in frame && frame.Ack.batch_id === 101 || "Error" in frame, "create link acknowledgement", 120_000);
                if (!("Ack" in ack)) throw Error(`link mutation refused: ${JSON.stringify(ack)}`);
                assert.ok((JSON.stringify(ack.Ack.stages)).includes("Accepted"));
                const changed = await waitFrame(sockets[1]!, frame => "Commands" in frame && frame.Commands.envelopes.some((row: { mutation_id: string }) => row.mutation_id === "layout-signed-original-create-link"), "link mutation committed", 120_000);
                if (!("Commands" in changed)) throw Error("missing committed link frontier");
                editor.socket.send(encodeClientFrame({ OriginalOpen: { request_id: 2, link_id: linkId, frontier: changed.Commands.frontier } }, "command"));
                const opened = await waitFrame(editor, frame => "OriginalOpened" in frame && frame.OriginalOpened.request_id === 2 || "OriginalError" in frame && frame.OriginalError.request_id === 2 || "OriginalMissing" in frame && frame.OriginalMissing.request_id === 2, "signed link open", 120_000);
                if (!("OriginalOpened" in opened)) throw Error(`signed link open refused: ${JSON.stringify(opened)}`);
                assert.strictEqual(opened.OriginalOpened.length, bytes.length);
                assert.deepStrictEqual(Buffer.from(opened.OriginalOpened.hash), Buffer.from(committed.OriginalUploadCommitted.hash));
                editor.socket.send(encodeClientFrame({ OriginalRead: { request_id: 2, offset: 0, length: bytes.length } }, "command"));
                const page = await waitFrame(editor, frame => "OriginalPage" in frame && frame.OriginalPage.request_id === 2 || "OriginalError" in frame && frame.OriginalError.request_id === 2, "signed original page", 120_000);
                if (!("OriginalPage" in page)) throw Error(`signed page refused: ${JSON.stringify(page)}`);
                assert.strictEqual(page.OriginalPage.offset, 0);
                assert.deepStrictEqual(Buffer.from(page.OriginalPage.bytes), bytes);
                editor.socket.send(encodeClientFrame({ OriginalRead: { request_id: 2, offset: 0, length: bytes.length } }, "command"));
                const replay = await waitFrame(editor, frame => frame !== page && ("OriginalPage" in frame && frame.OriginalPage.request_id === 2 || "OriginalError" in frame && frame.OriginalError.request_id === 2), "signed original replay page", 120_000);
                if (!("OriginalPage" in replay)) throw Error(`signed replay refused: ${JSON.stringify(replay)}`);
                assert.strictEqual(replay.OriginalPage.offset, 0);
                assert.deepStrictEqual(Buffer.from(replay.OriginalPage.bytes), bytes);
                await waitFrame(editor, frame => "OriginalClosed" in frame && frame.OriginalClosed.request_id === 2, "signed original closed after replay", 120_000);
                editor.socket.send(encodeClientFrame({ OriginalOpen: { request_id: 3, link_id: linkId, frontier: changed.Commands.frontier } }, "command"));
                const cancelOpen = await waitFrame(editor, frame => "OriginalOpened" in frame && frame.OriginalOpened.request_id === 3 || "OriginalError" in frame && frame.OriginalError.request_id === 3, "cancellable signed link open", 120_000);
                if (!("OriginalOpened" in cancelOpen)) throw Error(`cancellable signed link refused: ${JSON.stringify(cancelOpen)}`);
                editor.socket.send(encodeClientFrame({ OriginalCancel: { request_id: 3 } }, "command"));
                await waitFrame(editor, frame => "OriginalClosed" in frame && frame.OriginalClosed.request_id === 3, "signed original cancelled", 120_000);
                editor.socket.send(encodeClientFrame({ OriginalOpen: { request_id: 4, link_id: "layout-signed-original-missing", frontier: changed.Commands.frontier } }, "command"));
                const missing = await waitFrame(editor, frame => "OriginalMissing" in frame && frame.OriginalMissing.request_id === 4 || "OriginalError" in frame && frame.OriginalError.request_id === 4, "missing signed original", 120_000);
                if (!("OriginalMissing" in missing)) throw Error(`missing link query failed: ${JSON.stringify(missing)}`);
                assert.strictEqual(missing.OriginalMissing.link_known, false);

              } finally {
                for (const socket of sockets) socket.socket.close();
                const signal = AbortSignal.any([context.control.signal, AbortSignal.timeout(10_000)]);
                await new Promise<void>((resolve, reject) => {
                  const abort = () => reject(signal.reason);
                  if (signal.aborted) { abort(); return; }
                  signal.addEventListener("abort", abort, { once: true });
                  Promise.all(sockets.map(socket => socket.closed)).then(() => resolve(), reject).finally(() => signal.removeEventListener("abort", abort));
                });
              }
              await continuation?.(Object.freeze({ control: context.control, diagnosticsRoot: context.diagnosticsRoot, origin, spaceId, documentId, browserAuthor, plan: browserPlan.plan, actorId: browserPlan.grant.actorId }));
              await legacy?.(Object.freeze({ invocation, context, origin, spaceId, documentId, tokenA, fetchTimed }));
              if(options?.onNative){
                const readSession=async(token:string)=>{const response=await fetchTimed(`${origin}/auth/sessions/me`,{headers:{authorization:`Bearer ${token}`}});return{status:response.status,body:await response.text()};};
                const {userId}=await bindSignedLayoutBrowserAuthorV1(spaceId,{issue:async sequence=>{const envelope=await issueLocalCredential(run,nativeProfile.profileId,"native",sequence+2);try{return envelope.capability;}finally{envelope.capability="";}},readSession,grantAuthor:email=>cmd(tokenA,{kind:"upsert-member",spaceId,email,role:"author"})});
                const {runRunScript}=await import("../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🟦️.ts");
                const renderer=join(context.workspace,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint"),mode=readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode;let sequence=6;
                const timeout=options.nativeTimeoutMs;if(!Number.isSafeInteger(timeout)||timeout!<1||timeout!>3600000)throw Error("Finite Native journey timeout required");
                await withRequestedIssuedResourceControlV1(context.control,timeout!,nativeControl=>runRunScript({root:renderer,repoRoot:context.workspace,invocation},["layout",mode,"--app",target.appId],async(launch,appId,stateWitness,runtimeWitness)=>{
                  if(appId!==target.appId)throw Error("Exact trusted Layout app required");
                  await withSignedNativeLaunchesV1((onSpawn,onReceipt)=>launchSignedNativeAuthorV1({origin,spaceId,documentId,appId,userId},{issue:async()=>await issueLocalCredential(run,nativeProfile.profileId,"native",sequence++) as any,readSession,launch,...onSpawn?{onSpawn}:{},...onReceipt?{onReceipt}:{}}),nativeLaunch=>options.onNative!(Object.freeze({control:nativeControl,origin,spaceId,documentId,stateScopeId:stateWitness.scopeId,expectedEditWitness:originalPath,recheckState:stateWitness.recheck,runtime:runtimeWitness,launch:nativeLaunch})));
                },nativeControl,options.nativeArtifact));
              }
              if (options?.onDisposable) {
                const disposable = (await createLayoutDocument("Isolated Layout drawing witness")).ready!;
                assert.match(disposable.artifactId, /^artifact-[0-9a-f]{32}$/u);
                assert.notStrictEqual(disposable.artifactId, documentId);
                assert.strictEqual(disposable.kindId, target.artifactKind);
                assert.strictEqual(disposable.artifactSchema, target.artifactSchema);
                assert.deepStrictEqual(disposable.parentDialect, target.parentDialect);
                const pointerPlan = await openPlan(browserAuthor.token, 2, `${browserProfile.profileId}-pointer`, disposable.artifactId, disposable);
                assert.strictEqual(pointerPlan.plan.descriptorDigestV1, browserPlan.plan.descriptorDigestV1);
                await options.onDisposable(Object.freeze({ control: context.control, diagnosticsRoot: context.diagnosticsRoot, origin, spaceId, documentId: disposable.artifactId, browserAuthor, plan: pointerPlan.plan, actorId: pointerPlan.grant.actorId, disposable: true }));
              }
            } catch { throw Error("Signed Layout Hub scenario failed"); }
            finally { try { await finishLocalHub(run); } catch { throw Error("Signed Layout Hub shutdown failed"); } }
          }),
        ),
        options?.snapshotSourceRoot === undefined ? { snapshotSources: true } : { snapshotSourceRoot: options.snapshotSourceRoot, isolatedBackend: "sqlite" },
      );
}
