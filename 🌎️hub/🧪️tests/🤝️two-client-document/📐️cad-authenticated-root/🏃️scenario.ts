/** 📐️ A genuine two-client CAD root, under the retained Hub and trusted-catalog authorities. */
import { randomBytes } from "node:crypto";
import { cadReloadMatchesV1 } from "./🧬️reload/🟦️.ts";
import { cadSessionActorMatchesV1 } from "./🧬️session/🟦️.ts";
import { cadCreationReplayMatchesV1 } from "./🧬️creation/🟦️.ts";
import { cadForeignExchangeRefusedV1 } from "./🧬️exchange/🟦️.ts";
import { cadEventsConvergedV1 } from "./🧬️convergence/🟦️.ts";
import { directoryCommandRequestJson, sealDirectoryCommandRequestV1 } from "@semio-tech/framework/directory/io/text";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { requireIssuedResourceControlInvocationV1, scriptInvocationEnvironment, type ScriptInvocation } from "@semio-tech/process/routing";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import { captureOwnedCommandResultV1 } from "@semio-tech/process/owned-execution";
import { parseDocumentOpenPlanV1 } from "@semio-tech/framework-os/modules/directory/schema/document-open";
import { parseSpaceArtifactCreationStatusJsonV1 } from "@semio-tech/framework-os/modules/directory/io/text/space-artifact-creation-v1";
import { sealSpaceArtifactCreateV1 } from "@semio-tech/framework-os/modules/directory/schema/space-artifact-creation-v1";
import { parseDocumentSocketGrantReceiptV1, encodePackValue } from "@semio-tech/framework-os";
import { encodeClientFrame, decodeServerFrame } from "@semio-tech/framework-replication";
import { withBuiltLocalHubHostV1, withLocalHubHostTaskV1, startLocalHub, finishLocalHub, waitForReadiness, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS } from "../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { withPublishedIsolatedTrustedCatalogV1,withPublishedRetainedIsolatedTrustedCatalogV1 } from "../../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import {requireNativeBuildSchedulerCompatibilityV1} from "@semio-tech/process/native-release";
import {withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,verifyCheckoutSnapshotV1} from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {assertRetainedHubPreview2SourceV1} from "../../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📸️retained-preview2/🟦️.ts";
import {hubCadSourceScopeV1} from "../../../🧪️testing/🎛️run/📏️budget/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { trustedBootstrapRecordReceipt } from "../../../🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts";
import { trustedBootstrapExecutionProtocol } from "../../../🏗️bootstrap/🧾️provenance/🧮️bootstrap-claims/🟦️.ts";
import { prepareScenarioHarness, prepareSocketHelpers } from "../🧰️scenario-harness/🟦️.ts";

const accounts = [
  { email: "cad-root-a@example.org", password: "cad root author password a", display: "CAD Root A" },
  { email: "cad-root-b@example.org", password: "cad root author password b", display: "CAD Root B" },
] as const;

/** 📐️ Runs the actual isolated CAD scenario under the carried invocation and control. */
export async function runAuthenticatedCadRootV1(invocation:ScriptInvocation,phase:ResourceLeaseControl,backend:"sqlite",scope:"live"|"private-snapshot"="live"):Promise<void>{
      requireIssuedResourceControlInvocationV1(phase,invocation);
      if(backend!=="sqlite")throw Error("CAD root gate requires its isolated sqlite backend");
      const authority=readNativeCallerAuthorityV1(invocation.capabilities);
      if(scope!=="live"&&scope!=="private-snapshot")throw Error("Closed CAD source scope required");
      if(scope==="private-snapshot"&&(authority.role!=="build-orchestration"||!("selection" in authority.original)||hubCadSourceScopeV1(true,authority.original.buildMode,authority.original.selection)!==scope||authority.network.offline))throw Error("Exact online release private CAD Original required");
      const run=async(sourceRoot?:string)=>{
      const publish=sourceRoot===undefined?withPublishedIsolatedTrustedCatalogV1:withPublishedRetainedIsolatedTrustedCatalogV1;
      await withBuiltLocalHubHostV1(invocation, phase, (host, initial) =>
        publish(host, initial.control, trustedBootstrapSelectPackages("cad"), (candidate, actual, receipt, published) =>
          withLocalHubHostTaskV1(candidate, actual, async context => {
            const bundle = JSON.parse(readFileSync(receipt.bundlePath, "utf8"));
            const selected = bundle.packages?.find((row: any) => row.pluginId === "cad");
            const profile = bundle.profiles?.find((row: any) => row.id === receipt.profileId && row.generationId === receipt.generationId);
            const targets = profile?.openTargets?.filter((row: any) => row.package?.pluginId === "cad" && row.target?.role === "editor") ?? [];
            assert.strictEqual(selected?.packageId, "semio:cad");
            assert.strictEqual(targets.length, 1);
            const target = targets[0].target;
            assert.strictEqual(published.generationId, receipt.generationId);
            assert.strictEqual(published.bundleSha256, receipt.bundleSha256);
            for (const account of accounts) {
              const result = await captureOwnedCommandResultV1(context.binaryPath, ["credential", "set", "--email", account.email, "--display-name", account.display], context.root, { control: context.control, env: scriptInvocationEnvironment(invocation, { ...context.environment, OS_HUB_DATA: context.dataRoot, OS_HUB_STORAGE_BACKEND: "sqlite", OS_HUB_DIRECTORY_BACKEND: "sqlite" }), input: { version: 1, text: account.password }, output: { maximumBytes: 65536, maximumLines: 128 } });
              if (result.status !== 0 || result.signal !== null) throw Error(`CAD credential set failed: ${result.stderr}`);
            }
            const profiles = accounts.map((account, index) => ({ profileId: `cad-root-${index}`, subject: `cad-author-${index}`, displayName: account.display, allowedClientClasses: ["native", "mcp"] as const }));
            const run = await startLocalHub(candidate, profiles, { capture: true, credentialSignIn: true });
            try {
              const readiness = await waitForReadiness(run, false, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
              assert.strictEqual(readiness.artifactAuthority?.ready, true);
              assert.strictEqual(readiness.features?.openPlan, true);
              assert.strictEqual(readiness.features?.openPlanExchange, true);
              const origin = `http://127.0.0.1:${run.port}`;
              const { signIn, cmd, fetchTimed } = await prepareScenarioHarness({ waitReady: async () => readiness, run, origin, context, directoryCommandRequestJson, sealDirectoryCommandRequestV1 });
              const tokenA = await signIn(accounts[0].email, accounts[0].password, "cad-device-a");
              const tokenB = await signIn(accounts[1].email, accounts[1].password, "cad-device-b");
              assert.notStrictEqual(tokenA, tokenB);
              const created = await cmd(tokenA, { kind: "create-space", name: "Authenticated CAD root", spaceKind: "studio", visibility: "private" });
              assert.strictEqual(created.status, 202);
              const spaceId = created.json?.events?.find((row: any) => row.body?.kind === "space.created")?.body?.spaceId;
              assert.strictEqual(typeof spaceId, "string");
              assert.strictEqual((await cmd(tokenA, { kind: "upsert-member", spaceId, email: accounts[1].email, role: "author" })).status, 202);
              const route = `/spaces/${encodeURIComponent(spaceId)}/artifact-creations`;
              const headers = { authorization: `Bearer ${tokenA}`, "content-type": "application/json" };
              const catalogResponse = await fetchTimed(`${origin}${route}`, { headers });
              assert.strictEqual(catalogResponse.status, 200);
              const catalog = await catalogResponse.json();
              assert.strictEqual(catalog.catalogGenerationId, receipt.generationId);
              assert.strictEqual(catalog.kinds.some((row: any) => row.kindId === target.artifactKind && row.schema === target.artifactSchema && JSON.stringify(row.dialect) === JSON.stringify(target.parentDialect)), true);
              const request = sealSpaceArtifactCreateV1({ requestId: randomBytes(16).toString("hex"), expectedCatalogGenerationId: receipt.generationId, kindId: target.artifactKind, name: "Authenticated CAD root" });
              const accepted = await fetchTimed(`${origin}${route}`, { method: "POST", headers, body: JSON.stringify(request) });
              assert.ok(([200, 202]).includes(accepted.status));
              let creation = parseSpaceArtifactCreationStatusJsonV1(await accepted.text());
              const deadline = Date.now() + 300_000;
              for (;;) {
                assert.strictEqual(creation.requestId, request.requestId);
                assert.strictEqual(creation.spaceId, spaceId);
                assert.strictEqual(creation.catalogGenerationId, receipt.generationId);
                if (creation.phase === "ready") break;
                if (!["accepted", "preparing", "indeterminate"].includes(creation.phase) || Date.now() >= deadline) throw Error(`CAD root creation ended ${creation.phase}`);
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
              const ready = creation.ready!;
              assert.match(ready.artifactId, /^artifact-[0-9a-f]{32}$/u);
              assert.strictEqual(ready.kindId, target.artifactKind);
              assert.strictEqual(ready.artifactSchema, target.artifactSchema);
              assert.deepStrictEqual(ready.parentDialect, target.parentDialect);
              const documentId = ready.artifactId;
              const openPlan = async (token: string, index: number, clientId: string) => {
                const auth = { authorization: `Bearer ${token}`, "content-type": "application/json" };
                const base = `${origin}/spaces/${encodeURIComponent(spaceId)}/documents/${encodeURIComponent(documentId)}`;
                const response = await fetchTimed(`${base}/open-plan`, { method: "POST", headers: auth, body: JSON.stringify({ schema: "semio.hub.document-open-intent/v1", version: 1, scope: { spaceId, documentId }, requestedSurfaceId: target.surfaceId, clientInstanceId: clientId }) });
                assert.strictEqual(response.status, 200);
                const plan = parseDocumentOpenPlanV1(await response.json(), Date.now());
                assert.deepStrictEqual(plan.scope, { spaceId, documentId });
                assert.strictEqual(plan.catalog.generationId, receipt.generationId);
                assert.deepStrictEqual(plan.package, { pluginId: selected.pluginId, packageId: selected.packageId, version: selected.version, componentSha256: selected.component.sha256, componentBlake3: selected.component.blake3, descriptorByteSha256: selected.descriptor.sha256, executionProtocol: trustedBootstrapExecutionProtocol(selected.executionProtocol), componentReceipt: trustedBootstrapRecordReceipt(selected) });
                assert.deepStrictEqual(plan.artifact, { kind: target.artifactKind, schema: target.artifactSchema, packSchemaHash: target.packSchemaHash });
                assert.deepStrictEqual(plan.parentDialect, ready.parentDialect);
                assert.strictEqual(plan.surface.surfaceId, target.surfaceId);
                assert.strictEqual(plan.checkpoint.descriptorDigestV1, plan.descriptorDigestV1);
                assert.strictEqual(plan.checkpoint.baselineFrontier.documentId, documentId);
                const exchangeBody = JSON.stringify({ schema: "semio.hub.document-plan-socket-grant-intent/v1", version: 1, planReceipt: plan.receipt });
                const foreign = index === 0 ? await fetchTimed(`${base}/socket-grants`, { method: "POST", headers: { authorization: `Bearer ${tokenB}`, "content-type": "application/json" }, body: exchangeBody }) : undefined;
                const grantResponse = await fetchTimed(`${base}/socket-grants`, { method: "POST", headers: auth, body: exchangeBody });
                if (foreign !== undefined) assert.strictEqual(cadForeignExchangeRefusedV1(foreign.status, grantResponse.status), true);
                assert.strictEqual(grantResponse.status, 200);
                const grant = parseDocumentSocketGrantReceiptV1(await grantResponse.json());
                return { plan, grant, token, index, clientId };
              };
              const plans = await Promise.all([tokenA, tokenB].map((token, index) => openPlan(token, index, `cad-root-${index}`)));
              assert.strictEqual(plans[0]!.plan.descriptorDigestV1, plans[1]!.plan.descriptorDigestV1);
              assert.deepStrictEqual(plans[0]!.plan.checkpoint, plans[1]!.plan.checkpoint);
              assert.notStrictEqual(plans[0]!.grant.actorId, plans[1]!.grant.actorId);
              const scenario = { directoryTimings: { spaceListMs: 0, directoryPageMs: [] as number[] }, spaceId, documentId, surfaceId: target.surfaceId, artifactSchema: target.artifactSchema, packSchemaHashHex: target.packSchemaHash, hubOutput: () => run.output() };
              const { openSocket, waitFrame } = prepareSocketHelpers({ scenario, run, fetchTimed, origin, parseDocumentSocketGrantReceiptV1, wsOrigin: `ws://127.0.0.1:${run.port}`, decodeServerFrame, encodeClientFrame });
              const sockets = [];
              try {
                for (const { plan, grant, token, index } of plans) sockets.push(await openSocket({ label: `cad-root-${index}`, token, actor: grant.actorId, surfaceId: plan.surface.surfaceId, artifactSchema: plan.artifact.schema, packSchemaHashHex: plan.artifact.packSchemaHash, wsUrl: `ws://127.0.0.1:${run.port}/scopes/${encodeURIComponent(`${spaceId}/${documentId}`)}/document/ws?surface=${encodeURIComponent(plan.surface.surfaceId)}`, protocols: ["semio.session.v1", token] }));
                for (const [index, socket] of sockets.entries()) {
                  const session = await waitFrame(socket, frame => "Session" in frame, "CAD root Session");
                  assert.strictEqual(cadSessionActorMatchesV1(session, plans[index]!.grant.actorId), true);
                }
                assert.notStrictEqual(sockets[0]!.actor, sockets[1]!.actor);
                sockets[1]!.socket.close();
                await new Promise<void>((resolve, reject) => {
                  const timer = setTimeout(() => reject(Error("CAD root B socket did not close")), 15_000);
                  sockets[1]!.closed.then(() => { clearTimeout(timer); resolve(); }, error => { clearTimeout(timer); reject(error); });
                });
                const reloaded = await openPlan(tokenB, 1, "cad-root-1-reload");
                assert.strictEqual(cadReloadMatchesV1({firstClientId: plans[1]!.clientId, reloadClientId: reloaded.clientId, firstToken: plans[1]!.token, reloadToken: reloaded.token, otherToken: plans[0]!.token, firstActor: plans[1]!.grant.actorId, reloadActor: reloaded.grant.actorId, otherActor: plans[0]!.grant.actorId, firstCheckpoint: plans[1]!.plan.checkpoint, reloadCheckpoint: reloaded.plan.checkpoint}), true);
                assert.strictEqual(reloaded.plan.descriptorDigestV1, plans[1]!.plan.descriptorDigestV1);
                const reopened = await openSocket({ label: "cad-root-1-reload", token: reloaded.token, actor: reloaded.grant.actorId, surfaceId: reloaded.plan.surface.surfaceId, artifactSchema: reloaded.plan.artifact.schema, packSchemaHashHex: reloaded.plan.artifact.packSchemaHash, wsUrl: `ws://127.0.0.1:${run.port}/scopes/${encodeURIComponent(`${spaceId}/${documentId}`)}/document/ws?surface=${encodeURIComponent(reloaded.plan.surface.surfaceId)}`, protocols: ["semio.session.v1", reloaded.token] });
                sockets.push(reopened);
                const reloadSession = await waitFrame(reopened, frame => "Session" in frame, "reloaded CAD root Session");
                assert.strictEqual(cadSessionActorMatchesV1(reloadSession, reloaded.grant.actorId), true);

                const cadFixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json", import.meta.url), "utf8")) as { envelopes: { mutationId: string; diffSchema: string; diffBase64: string; inverseSchema: string; inverseBase64: string; snapshotSha256After: string }[]; finalSha256: string; baseSnapshotSha256: string };
                assert.strictEqual(cadFixture.finalSha256, cadFixture.baseSnapshotSha256);
                const sendFixture = (socket: typeof sockets[number], row: typeof cadFixture.envelopes[number], batch: number) => socket.socket.send(encodeClientFrame({ Commands: { batch_id: batch, envelopes: [{ mutation_id: row.mutationId, document_id: documentId, actor: socket.actor, dependencies: [], observed: null, target: [], diff: { schema: row.diffSchema, payload: Array.from(Buffer.from(row.diffBase64, "base64")) }, inverse: { schema: row.inverseSchema, payload: Array.from(Buffer.from(row.inverseBase64, "base64")) }, timestamp: { actor: 1, physical_ms: Date.now(), logical: 0 }, transaction: null, verb: null }] } }, "command"));
                const payloadOf = (frame: any, id: string) => frame.Commands.envelopes.find((row: any) => row.mutation_id === id);
                const editorA = sockets[0]!, committed = cadFixture.envelopes.map(row => row.mutationId);
                sendFixture(editorA, cadFixture.envelopes[0]!, 101);
                assert.ok((JSON.stringify((await waitFrame(editorA, frame => "Ack" in frame && frame.Ack.batch_id === 101, "CAD fixture 1 Ack")).Ack.stages)).includes("Accepted"));
                const first = await waitFrame(reopened, frame => "Commands" in frame && payloadOf(frame, committed[0]!) !== undefined, "B observes CAD fixture 1");
                assert.strictEqual(Buffer.from(payloadOf(first, committed[0]!).diff.payload).toString("base64"), cadFixture.envelopes[0]!.diffBase64);
                reopened.socket.close();
                await Promise.race([reopened.closed, new Promise((_, reject) => setTimeout(() => reject(Error("CAD root B did not drop")), 15_000))]);
                for (const [index, row] of cadFixture.envelopes.slice(1).entries()) {
                  sendFixture(editorA, row, 102 + index);
                  assert.ok((JSON.stringify((await waitFrame(editorA, frame => "Ack" in frame && frame.Ack.batch_id === 102 + index, `CAD fixture ${index + 2} Ack while B is away`)).Ack.stages)).includes("Accepted"));
                }
                const back = await openPlan(tokenB, 1, "cad-root-1-reconnect");
                assert.strictEqual(back.grant.actorId, plans[1]!.grant.actorId);
                const rejoined = await openSocket({ label: "cad-root-1-reconnect", token: back.token, actor: back.grant.actorId, surfaceId: back.plan.surface.surfaceId, artifactSchema: back.plan.artifact.schema, packSchemaHashHex: back.plan.artifact.packSchemaHash, wsUrl: `ws://127.0.0.1:${run.port}/scopes/${encodeURIComponent(`${spaceId}/${documentId}`)}/document/ws?surface=${encodeURIComponent(back.plan.surface.surfaceId)}`, protocols: ["semio.session.v1", back.token] });
                sockets.push(rejoined);
                await waitFrame(rejoined, frame => "Session" in frame, "reconnected CAD root Session");
                await waitFrame(rejoined, frame => "Commands" in frame && payloadOf(frame, committed[committed.length - 1]!) !== undefined, "B catches up to the last CAD fixture envelope");
                const observed = rejoined.frames.flatMap((frame: any) => "Commands" in frame ? frame.Commands.envelopes.map((row: any) => row.mutation_id as string) : []);
                assert.strictEqual(cadEventsConvergedV1(committed, observed), true, JSON.stringify(observed));
                for (const row of cadFixture.envelopes) {
                  const frame = rejoined.frames.find((candidate: any) => "Commands" in candidate && payloadOf(candidate, row.mutationId) !== undefined);
                  assert.strictEqual(Buffer.from(payloadOf(frame, row.mutationId).diff.payload).toString("base64"), row.diffBase64, `${row.mutationId} bytes after the reconnect`);
                }
              } finally { for (const socket of sockets) socket.socket.close(); }
            } catch (error) { console.error(run.output().slice(-12000)); throw error; }
            finally { await finishLocalHub(run); }
          }),
        ),
        sourceRoot===undefined?{snapshotSources:true,isolatedBackend:backend}:{snapshotSourceRoot:sourceRoot,isolatedBackend:backend},
      );
      };
      if(scope==="live")return run();
      const useSnapshot=async(snapshot:Readonly<{root:string;digest:string}>)=>{
       const verify=async()=>{const result=await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true,immutableFiles:true,signal:phase.signal,onProgress:async files=>{if(files%2000===0)await phase.publish({resource:"cad:snapshot-verify:"+files,mode:"shared",elapsedMs:0});}});if(!result.ok||result.extra.length!==0||result.digest!==snapshot.digest)throw Error("Exact private CAD snapshot changed");};
       await verify();requireNativeBuildSchedulerCompatibilityV1({cwd:snapshot.root,originCwd:authority.repositoryRoot,schedulerFromPreparedCut:true,environment:{...process.env,SEMIO_BUILD_MODE:"release"}});await assertRetainedHubPreview2SourceV1(snapshot.root,phase);await run(snapshot.root);await verify();console.log("authenticated-cad-source: private-snapshot "+snapshot.digest);
      };
      return authority.sourceRoot===authority.repositoryRoot?withCheckoutSnapshotV1({workspace:authority.repositoryRoot,signal:phase.signal,omitGeneratedOutputLinks:true},useSnapshot):withExistingCheckoutSnapshotV1(authority.repositoryRoot,authority.sourceRoot,phase.signal,useSnapshot);
}
