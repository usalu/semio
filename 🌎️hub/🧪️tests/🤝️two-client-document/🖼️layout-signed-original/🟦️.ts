/** 📐️ A genuine two-client Layout root, under the retained Hub and trusted-catalog authorities. */
import { createHash, randomBytes } from "node:crypto";
import { SIGNED_ORIGINAL_COMPLETION_MARKER_V1 } from "../../../🧪️testing/🎛️run/🧾️completion/🟦️.ts";
import { cadSessionActorMatchesV1 } from "../📐️cad-authenticated-root/🧬️session/🟦️.ts";
import { cadCreationReplayMatchesV1 } from "../📐️cad-authenticated-root/🧬️creation/🟦️.ts";
import { cadForeignExchangeRefusedV1 } from "../📐️cad-authenticated-root/🧬️exchange/🟦️.ts";
import { HUB_CAD_ROOT_TEST_MILLISECONDS_V1 } from "../../../🧪️testing/🎛️run/📏️budget/🟦️.ts";
import { directoryCommandRequestJson, sealDirectoryCommandRequestV1 } from "@semio-tech/framework/directory/io/text";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { receiveScriptProcessInvocation, scriptInvocationEnvironment } from "@semio-tech/process/routing";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { captureOwnedCommandResultV1 } from "@semio-tech/process/owned-execution";
import { parseDocumentOpenPlanV1 } from "@semio-tech/framework-os/modules/directory/schema/document-open";
import { parseSpaceArtifactCreationStatusJsonV1 } from "@semio-tech/framework-os/modules/directory/io/text/space-artifact-creation-v1";
import { sealSpaceArtifactCreateV1 } from "@semio-tech/framework-os/modules/directory/schema/space-artifact-creation-v1";
import { parseDocumentSocketGrantReceiptV1 } from "@semio-tech/framework-os";
import { encodeClientFrame, decodeServerFrame } from "@semio-tech/framework-replication";
import { withBuiltLocalHubHostV1, withLocalHubHostTaskV1, startLocalHub, finishLocalHub, waitForReadiness, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS } from "../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { withPublishedIsolatedTrustedCatalogV1 } from "../../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { trustedBootstrapRecordReceipt } from "../../../🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts";
import { trustedBootstrapExecutionProtocol } from "../../../🏗️bootstrap/🧾️provenance/🧮️bootstrap-claims/🟦️.ts";
import { prepareScenarioHarness, prepareSocketHelpers } from "../🧰️scenario-harness/🟦️.ts";

const accounts = [
  { email: "cad-root-a@example.org", password: "cad root author password a", display: "CAD Root A" },
  { email: "cad-root-b@example.org", password: "cad root author password b", display: "CAD Root B" },
] as const;

describe.skipIf(process.env.HUB_E2E !== "1" || process.env.HUB_LAYOUT_SIGNED_ORIGINAL_E2E !== "1")("isolated Layout original upload", () => {
  it("uploads exact original bytes through the isolated signed Layout document", async () => {
    await receiveScriptProcessInvocation(process.env, invocation => {
      if (process.env.HUB_E2E_BACKEND !== "sqlite") throw Error("Layout root gate requires its isolated sqlite backend");
      const phase = scriptCompilerAdmissionControlV1(invocation, "hub:cad-root-e2e", 0);
      return withBuiltLocalHubHostV1(invocation, phase, (host, initial) =>
        withPublishedIsolatedTrustedCatalogV1(host, initial.control, trustedBootstrapSelectPackages("layout"), (candidate, actual, receipt, published) =>
          withLocalHubHostTaskV1(candidate, actual, async context => {
            const bundle = JSON.parse(readFileSync(receipt.bundlePath, "utf8"));
            const selected = bundle.packages?.find((row: any) => row.pluginId === "layout");
            const profile = bundle.profiles?.find((row: any) => row.id === receipt.profileId && row.generationId === receipt.generationId);
            const targets = profile?.openTargets?.filter((row: any) => row.package?.pluginId === "layout" && row.target?.role === "editor") ?? [];
            expect(selected?.packageId).toBe("semio:layout");
            expect(targets.length).toBe(1);
            const target = targets[0].target;
            expect(published.generationId).toBe(receipt.generationId);
            expect(published.bundleSha256).toBe(receipt.bundleSha256);
            for (const account of accounts) {
              const result = await captureOwnedCommandResultV1(context.binaryPath, ["credential", "set", "--email", account.email, "--display-name", account.display], context.root, { control: context.control, env: scriptInvocationEnvironment(invocation, { ...context.environment, OS_HUB_DATA: context.dataRoot, OS_HUB_STORAGE_BACKEND: "sqlite", OS_HUB_DIRECTORY_BACKEND: "sqlite" }), input: { version: 1, text: account.password }, output: { maximumBytes: 65536, maximumLines: 128 } });
              if (result.status !== 0 || result.signal !== null) throw Error(`CAD credential set failed: ${result.stderr}`);
            }
            const profiles = accounts.map((account, index) => ({ profileId: `cad-root-${index}`, subject: `cad-author-${index}`, displayName: account.display, allowedClientClasses: ["native", "mcp"] as const }));
            const run = await startLocalHub(candidate, profiles, { capture: true, credentialSignIn: true });
            try {
              const readiness = await waitForReadiness(run, false, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
              expect(readiness.artifactAuthority?.ready).toBe(true);
              expect(readiness.features?.openPlan).toBe(true);
              expect(readiness.features?.openPlanExchange).toBe(true);
              const origin = `http://127.0.0.1:${run.port}`;
              const { signIn, cmd, fetchTimed } = await prepareScenarioHarness({ waitReady: async () => readiness, run, origin, context, directoryCommandRequestJson, sealDirectoryCommandRequestV1 });
              const tokenA = await signIn(accounts[0].email, accounts[0].password, "cad-device-a");
              const tokenB = await signIn(accounts[1].email, accounts[1].password, "cad-device-b");
              expect(tokenA).not.toBe(tokenB);
              const created = await cmd(tokenA, { kind: "create-space", name: "Isolated Layout original", spaceKind: "studio", visibility: "private" });
              expect(created.status).toBe(202);
              const spaceId = created.json?.events?.find((row: any) => row.body?.kind === "space.created")?.body?.spaceId;
              expect(typeof spaceId).toBe("string");
              expect((await cmd(tokenA, { kind: "upsert-member", spaceId, email: accounts[1].email, role: "author" })).status).toBe(202);
              const route = `/spaces/${encodeURIComponent(spaceId)}/artifact-creations`;
              const headers = { authorization: `Bearer ${tokenA}`, "content-type": "application/json" };
              const catalogResponse = await fetchTimed(`${origin}${route}`, { headers });
              expect(catalogResponse.status).toBe(200);
              const catalog = await catalogResponse.json();
              expect(catalog.catalogGenerationId).toBe(receipt.generationId);
              expect(catalog.kinds.some((row: any) => row.kindId === target.artifactKind && row.schema === target.artifactSchema && JSON.stringify(row.dialect) === JSON.stringify(target.parentDialect))).toBe(true);
              const request = sealSpaceArtifactCreateV1({ requestId: randomBytes(16).toString("hex"), expectedCatalogGenerationId: receipt.generationId, kindId: target.artifactKind, name: "Isolated Layout original" });
              const accepted = await fetchTimed(`${origin}${route}`, { method: "POST", headers, body: JSON.stringify(request) });
              expect([200, 202]).toContain(accepted.status);
              let creation = parseSpaceArtifactCreationStatusJsonV1(await accepted.text());
              const deadline = Date.now() + 300_000;
              for (;;) {
                expect(creation.requestId).toBe(request.requestId);
                expect(creation.spaceId).toBe(spaceId);
                expect(creation.catalogGenerationId).toBe(receipt.generationId);
                if (creation.phase === "ready") break;
                if (!["accepted", "preparing", "indeterminate"].includes(creation.phase) || Date.now() >= deadline) throw Error(`Layout root creation ended ${creation.phase}`);
                await new Promise(resolve => setTimeout(resolve, 250));
                const response = await fetchTimed(`${origin}${route}/${request.requestId}`, { headers });
                expect([200, 202]).toContain(response.status);
                creation = parseSpaceArtifactCreationStatusJsonV1(await response.text());
              }
              const replayResponse = await fetchTimed(`${origin}${route}`, { method: "POST", headers, body: JSON.stringify(request) });
              expect(replayResponse.status).toBe(200);
              const replay = parseSpaceArtifactCreationStatusJsonV1(await replayResponse.text());
              const peerRead = await fetchTimed(`${origin}${route}/${request.requestId}`, { headers: { authorization: `Bearer ${tokenB}` } });
              expect(cadCreationReplayMatchesV1(creation, replay, peerRead.status)).toBe(true);
              const ready = creation.ready!;
              expect(ready.artifactId).toMatch(/^artifact-[0-9a-f]{32}$/u);
              expect(ready.kindId).toBe(target.artifactKind);
              expect(ready.artifactSchema).toBe(target.artifactSchema);
              expect(ready.parentDialect).toEqual(target.parentDialect);
              const documentId = ready.artifactId;
              const openPlan = async (token: string, index: number, clientId: string) => {
                const auth = { authorization: `Bearer ${token}`, "content-type": "application/json" };
                const base = `${origin}/spaces/${encodeURIComponent(spaceId)}/documents/${encodeURIComponent(documentId)}`;
                const response = await fetchTimed(`${base}/open-plan`, { method: "POST", headers: auth, body: JSON.stringify({ schema: "semio.hub.document-open-intent/v1", version: 1, scope: { spaceId, documentId }, requestedSurfaceId: target.surfaceId, clientInstanceId: clientId }) });
                expect(response.status).toBe(200);
                const plan = parseDocumentOpenPlanV1(await response.json(), Date.now());
                expect(plan.scope).toEqual({ spaceId, documentId });
                expect(plan.catalog.generationId).toBe(receipt.generationId);
                expect(plan.package).toEqual({ pluginId: selected.pluginId, packageId: selected.packageId, version: selected.version, componentSha256: selected.component.sha256, componentBlake3: selected.component.blake3, descriptorByteSha256: selected.descriptor.sha256, executionProtocol: trustedBootstrapExecutionProtocol(selected.executionProtocol), componentReceipt: trustedBootstrapRecordReceipt(selected) });
                expect(plan.artifact).toEqual({ kind: target.artifactKind, schema: target.artifactSchema, packSchemaHash: target.packSchemaHash });
                expect(plan.parentDialect).toEqual(ready.parentDialect);
                expect(plan.surface.surfaceId).toBe(target.surfaceId);
                expect(plan.checkpoint.descriptorDigestV1).toBe(plan.descriptorDigestV1);
                expect(plan.checkpoint.baselineFrontier.documentId).toBe(documentId);
                const exchangeBody = JSON.stringify({ schema: "semio.hub.document-plan-socket-grant-intent/v1", version: 1, planReceipt: plan.receipt });
                const foreign = index === 0 ? await fetchTimed(`${base}/socket-grants`, { method: "POST", headers: { authorization: `Bearer ${tokenB}`, "content-type": "application/json" }, body: exchangeBody }) : undefined;
                const grantResponse = await fetchTimed(`${base}/socket-grants`, { method: "POST", headers: auth, body: exchangeBody });
                if (foreign !== undefined) expect(cadForeignExchangeRefusedV1(foreign.status, grantResponse.status)).toBe(true);
                expect(grantResponse.status).toBe(200);
                const grant = parseDocumentSocketGrantReceiptV1(await grantResponse.json());
                return { plan, grant, token, index, clientId };
              };
              const plans = await Promise.all([tokenA, tokenB].map((token, index) => openPlan(token, index, `cad-root-${index}`)));
              expect(plans[0]!.plan.descriptorDigestV1).toBe(plans[1]!.plan.descriptorDigestV1);
              expect(plans[0]!.plan.checkpoint).toEqual(plans[1]!.plan.checkpoint);
              expect(plans[0]!.grant.actorId).not.toBe(plans[1]!.grant.actorId);
              const scenario = { directoryTimings: { spaceListMs: 0, directoryPageMs: [] as number[] }, spaceId, documentId, surfaceId: target.surfaceId, artifactSchema: target.artifactSchema, packSchemaHashHex: target.packSchemaHash, hubOutput: () => run.output() };
              const { openSocket, waitFrame } = prepareSocketHelpers({ scenario, run, fetchTimed, origin, parseDocumentSocketGrantReceiptV1, wsOrigin: `ws://127.0.0.1:${run.port}`, decodeServerFrame, encodeClientFrame });
              const sockets = [];
              try {
                for (const { plan, grant, token, index } of plans) sockets.push(await openSocket({ label: `cad-root-${index}`, token, actor: grant.actorId, surfaceId: plan.surface.surfaceId, artifactSchema: plan.artifact.schema, packSchemaHashHex: plan.artifact.packSchemaHash, wsUrl: `ws://127.0.0.1:${run.port}/scopes/${encodeURIComponent(`${spaceId}/${documentId}`)}/document/ws?surface=${encodeURIComponent(plan.surface.surfaceId)}`, protocols: ["semio.session.v1", token] }));
                for (const [index, socket] of sockets.entries()) {
                  const session = await waitFrame(socket, frame => "Session" in frame, "Layout root Session");
                  expect(cadSessionActorMatchesV1(session, plans[index]!.grant.actorId)).toBe(true);
                }
                expect(sockets[0]!.actor).not.toBe(sockets[1]!.actor);
                const editor = sockets[0]!;
                const bytes = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/aX8AAAAASUVORK5CYII=", "base64");
                const requestId = 1;
                editor.socket.send(encodeClientFrame({ OriginalUploadOpen: { request_id: requestId, frontier: editor.welcome.server_frontier, length: bytes.length, media_type: "image/png" } }));
                await waitFrame(editor, frame => "OriginalUploadOpened" in frame && frame.OriginalUploadOpened.request_id === requestId, "original upload opened");
                editor.socket.send(encodeClientFrame({ OriginalUploadPage: { request_id: requestId, offset: 0, bytes: Array.from(bytes) } }));
                await waitFrame(editor, frame => "OriginalUploadAccepted" in frame && frame.OriginalUploadAccepted.request_id === requestId && frame.OriginalUploadAccepted.next_offset === bytes.length, "original page accepted");
                editor.socket.send(encodeClientFrame({ OriginalUploadCommit: { request_id: requestId } }));
                const committed = await waitFrame(editor, frame => "OriginalUploadCommitted" in frame && frame.OriginalUploadCommitted.request_id === requestId, "original upload committed");
                if (!("OriginalUploadCommitted" in committed)) throw Error("missing original receipt");
                expect(committed.OriginalUploadCommitted.length).toBe(bytes.length);
                expect(Buffer.from(committed.OriginalUploadCommitted.hash).toString("hex")).toBe(createHash("sha256").update(bytes).digest("hex"));
              } finally { for (const socket of sockets) socket.socket.close(); }
            } catch (error) { console.error(run.output().slice(-12000)); throw error; }
            finally { await finishLocalHub(run); }
          }),
        ),
        { snapshotSources: true },
      );
    });
    console.log(SIGNED_ORIGINAL_COMPLETION_MARKER_V1);
  }, HUB_CAD_ROOT_TEST_MILLISECONDS_V1);
});
