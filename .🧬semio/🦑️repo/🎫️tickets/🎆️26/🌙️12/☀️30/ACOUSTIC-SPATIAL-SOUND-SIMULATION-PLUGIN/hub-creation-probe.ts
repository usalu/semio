import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { csvParse } from "d3-dsv";
import { decodeDescriptorPairBytesV1 } from "@semio-tech/plugin-registry/catalog-verification/descriptor-pair";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { mcpServerEntries } from "@semio-tech/framework-os-mcp";
import { mcpJsonArrayV1, mcpJsonPathV1 } from "@semio-tech/framework-os-mcp/stdio/session/data";
import { withDelegatedMcpClientSessionV1, withMcpDelegationCleanupV1 } from "@semio-tech/framework-os-mcp/stdio/session/published";
import { createIssuedResourceControlV1, receiveScriptProcessInvocation, withRequestedIssuedResourceControlV1, type ScriptInvocation } from "@semio-tech/process/routing";
import { createSpaceCommandV1 } from "@semio-tech/framework/directory/spaces";
import { directoryCommandRequestJson, sealDirectoryCommandRequestV1 } from "@semio-tech/framework/directory/io/text";
import { sealSpaceArtifactCreateV1 } from "@semio-tech/framework-os/modules/directory/schema/space-artifact-creation-v1";
import { decodeServerFrame, encodeClientFrame } from "@semio-tech/framework-replication";
import { decodeProjectFile } from "../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/project.mjs";
import { decodeRoomStl } from "../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/room-stl.mjs";
import { decodeRoomObj } from "../../../../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/room-obj.mjs";

type AcceptanceClient = Parameters<Parameters<typeof withDelegatedMcpClientSessionV1>[3]>[0];

const {
  withPublishedLocalHubHostV1, startLocalHub, freeLoopbackPort, waitForReadiness, finishLocalHub,
} = await import("../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts");
const { issueLocalCredential } = await import("../../../../../../../🌎️hub/🚀️local-bootstrap/🔐️credential-issuance/🟦️.ts");
const { trustedBootstrapSelectPackages } = await import("../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts");
const { withMaterializedTrustedCatalogBundleV1 } = await import("../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts");

const kindId = "s.acoustic.room";
const surfaceId = "s.acoustic.room@1/*#editor";
const documentSchema = "acoustic.room";
const editorActions = [
  { id: "setTemperature", query: "temperature", input: { temperature: 30 } },
  { id: "setAirAbsorption", query: "air absorption", input: { relativeHumidity: 80, airAbsorption: true } },
  { id: "setDimensions", query: "dimensions", input: { width: 9, depth: 7, height: 3 } },
  { id: "setField", query: "edit room field", input: { group: "setDimensions", field: "height", value: "3.4", id: "" } },
  { id: "setAbsorption", query: "absorption", input: { boundary: "left", hz125: 0.15, hz250: 0.25, hz500: 0.35, hz1000: 0.45, hz2000: 0.55, hz4000: 0.65 } },
  { id: "moveSource", query: "move source", input: { id: "source-1", x: 3, y: 4, z: 1.5 } },
  { id: "moveReceiver", query: "move listener", input: { id: "receiver-1", x: 7, y: 5, z: 1.5 } },
  { id: "setSourcePower", query: "source power", input: { id: "source-1", power: 2 } },
  { id: "setSourceDirectivity", query: "source directivity", input: { id: "source-1", heading: 90, directivity: "cardioid" } },
  { id: "setReceiverHeading", query: "listener heading", input: { id: "receiver-1", heading: 90 } },
  { id: "addSource", query: "add source", input: { id: "probe-source", x: 2, y: 3, z: 1.5, power: 1.5 } },
  { id: "addReceiver", query: "add listener", input: { id: "probe-listener", x: 5, y: 3, z: 1.2, heading: -45 } },
  { id: "removeSource", query: "remove source", input: { id: "probe-source" } },
  { id: "removeReceiver", query: "remove listener", input: { id: "probe-listener" } },
] as const;

const authorProfile = {
  profileId: "developer",
  subject: "local-acoustic-room-creation",
  displayName: "Acoustic acceptance author",
  allowedClientClasses: ["react-relay"] as const,
};

const peerProfile = {
  profileId: "user-2",
  subject: "local-acoustic-room-peer",
  displayName: "Acoustic acceptance collaborator",
  allowedClientClasses: ["react-relay"] as const,
};

function mcpScopes() {
  const entry = mcpServerEntries(fileURLToPath(new URL("../../../../../../../", import.meta.url))).semio;
  const args = entry?.args ?? [];
  const index = args.indexOf("--scopes");
  return index < 0 ? "workspace.read,artifact.write" : String(args[index + 1]);
}

function waitFor<T>(socket: WebSocket, event: string, callback: (event: Event) => T | undefined, signal: AbortSignal): Promise<T> {
  signal.throwIfAborted();
  return new Promise((resolve, reject) => {
    const cleanup = () => {
      socket.removeEventListener(event, receive);
      socket.removeEventListener("close", closed);
      socket.removeEventListener("error", closed);
      signal.removeEventListener("abort", aborted);
    };
    const closed = () => {
      cleanup();
      reject(new Error("Acoustic document socket closed before " + event));
    };
    const aborted = () => {
      cleanup();
      reject(signal.reason);
    };
    const receive = (message: Event) => {
      try {
        const value = callback(message);
        if (value === undefined) return;
        cleanup();
        resolve(value);
      } catch (error) {
        cleanup();
        reject(error);
      }
    };
    socket.addEventListener(event, receive);
    socket.addEventListener("close", closed);
    socket.addEventListener("error", closed);
    signal.addEventListener("abort", aborted, { once: true });
  });
}

const descriptorRoot = new URL("../../../../../../../🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/", import.meta.url);

/** 🛂️ Checks the persisted exchange routes in the canonical component description before starting a Hub. */
export async function verifyAcousticArtifactDescriptor() {
  const [json, pack] = await Promise.all([
    readFile(new URL("🔣️.json", descriptorRoot)),
    readFile(new URL("🛂️.descriptor.semio", descriptorRoot)),
  ]);
  const { record } = decodeDescriptorPairBytesV1(json, pack);
  assert.equal(record.packageId, "semio:acoustic");
  const contributions = record.contributions as { ioEntries?: readonly {
    from: { artifactKind: string; standard: string; subset: string };
    into: { artifactKind: string; standard: string; subset: string };
    fidelity: string;
  }[] } | undefined;
  assert.ok(Array.isArray(contributions?.ioEntries), "The Acoustic descriptor must publish its artifact routes.");
  const name = ({ artifactKind, standard, subset }: { artifactKind: string; standard: string; subset: string }) =>
    artifactKind + "@" + standard + "/" + subset;
  const routes = new Set(contributions.ioEntries.map(({ from, into, fidelity }) => [name(from), name(into), fidelity].join(" → ")));
  const room = kindId + "@1/*";
  const stl = "s.stdio.stl@ascii/*";
  const obj = "s.stdio.obj@3.0/*";
  const text = "framework.io.text@utf-8/*";
  for (const [from, into, fidelity] of [
    [stl, room, "Lossy"], [room, stl, "Lossy"],
    [obj, room, "Lossy"], [room, obj, "Lossy"],
    [room, "s.stdio.csv@rfc4180/*", "Lossy"], [room, "s.stdio.wav@riff-pcm/*", "Lossy"],
    [text, room, "Semantic"], [room, text, "Semantic"],
  ]) {
    assert.ok(routes.has([from, into, fidelity].join(" → ")), "Missing Acoustic artifact conversion from " + from + " to " + into);
  }
}

/** 🔊️ Checks trusted publication, native default-room genesis and open grants for two authors in an owned local Hub. */
export async function verifyAcousticHubCreation(original: ScriptInvocation) {
  await verifyAcousticArtifactDescriptor();
  const request = createIssuedResourceControlV1(original, "acoustic:hub-creation", 240_000);
  return withPublishedLocalHubHostV1(original, request, (host, context) =>
    withMaterializedTrustedCatalogBundleV1(host, context.control, trustedBootstrapSelectPackages("acoustic"), async (_receipt, phaseControl) => {
      const port = await freeLoopbackPort();
      const origin = "http://127.0.0.1:" + port;
      const start = () => startLocalHub(host, [authorProfile, peerProfile], { port, capture: true });
      let run: Awaited<ReturnType<typeof start>> | undefined = await start();
      const sockets: WebSocket[] = [];
      try {
        await waitForReadiness(run, false, 30_000);
        const authorToken = (await issueLocalCredential(run, authorProfile.profileId, "react-relay", 2)).capability;
        const peerToken = (await issueLocalCredential(run, peerProfile.profileId, "react-relay", 3)).capability;
        assert.ok(authorToken);
        assert.ok(peerToken);
        const hubFor = (token: string) => (method: string, path: string, body?: unknown, encode = JSON.stringify) =>
          withRequestedIssuedResourceControlV1(phaseControl, 30_000, async ({ signal }) => {
            const response = await fetch(origin + path, {
              method,
              headers: { authorization: "Bearer " + token, origin, ...(body === undefined ? {} : { "content-type": "application/json" }) },
              ...(body === undefined ? {} : { body: encode(body) }),
              signal,
            });
            assert.ok(response.ok, method + " " + path + " returned " + response.status);
            const text = await response.text();
            return text ? JSON.parse(text) : null;
          });

        const hub = hubFor(authorToken);
        const peerHub = hubFor(peerToken);
        const [author, peer] = await Promise.all([hub("GET", "/auth/sessions/me"), peerHub("GET", "/auth/sessions/me")]);
        assert.ok(author.userId && peer.userId && peer.email);
        assert.notEqual(author.userId, peer.userId, "The probe uses two distinct users.");

        const name = "Acoustic acceptance " + crypto.randomUUID();
        const spaceCommand = sealDirectoryCommandRequestV1(crypto.randomUUID().replaceAll("-", ""), createSpaceCommandV1(name, "atelier", "private"));
        await hub("POST", "/directory/commands", spaceCommand, (body) => directoryCommandRequestJson(body as typeof spaceCommand));
        const spaces = await hub("GET", "/directory/spaces");
        const spaceId = spaces.find((entry: { space?: { name?: string } }) => entry.space?.name === name)?.space?.id;
        assert.ok(spaceId, "The local author’s space was created.");

        const addPeer = sealDirectoryCommandRequestV1(crypto.randomUUID().replaceAll("-", ""), { kind: "upsert-member", spaceId, email: peer.email, role: "author" });
        await hub("POST", "/directory/commands", addPeer, (body) => directoryCommandRequestJson(body as typeof addPeer));
        const peerSpaces = await peerHub("GET", "/directory/spaces");
        assert.ok(peerSpaces.some((entry: { space?: { id?: string }; access?: string }) => entry.space?.id === spaceId && entry.access === "author"), "The collaborator has author access to the private room space.");

        const path = "/spaces/" + encodeURIComponent(spaceId) + "/artifact-creations";
        const catalog = await hub("GET", path);
        assert.ok(catalog.kinds.find((row: { kindId: string }) => row.kindId === kindId), "The trusted catalog admits the Acoustic editor.");
        const requestId = crypto.randomUUID().replaceAll("-", "");
        let creation = await hub("POST", path, sealSpaceArtifactCreateV1({ requestId, expectedCatalogGenerationId: catalog.catalogGenerationId, kindId, name }));
        const deadline = Date.now() + 30_000;
        while (["accepted", "preparing"].includes(creation.phase) && Date.now() < deadline) {
          await delay(200, undefined, { signal: phaseControl.signal });
          creation = await hub("GET", path + "/" + requestId);
        }
        assert.equal(creation.phase, "ready", "The Hub created and persisted the default Acoustic room.");
        const documentId = creation.ready?.artifactId;
        assert.ok(documentId);

        async function openSurface(token: string) {
          const hub = hubFor(token);
          const documentPath = "/spaces/" + encodeURIComponent(spaceId) + "/documents/" + encodeURIComponent(documentId);
          const plan = await hub("POST", documentPath + "/open-plan", {
            schema: "semio.hub.document-open-intent/v1", version: 1, scope: { spaceId, documentId }, requestedSurfaceId: surfaceId, clientInstanceId: crypto.randomUUID(),
          });
          assert.equal(plan.surface?.surfaceId, surfaceId);
          assert.equal(plan.artifact?.schema, documentSchema);
          assert.match(plan.artifact?.packSchemaHash, /^[a-f0-9]{64}$/i);
          await hub("POST", documentPath + "/socket-grants", {
            schema: "semio.hub.document-plan-socket-grant-intent/v1", version: 1, planReceipt: plan.receipt,
          });
          const scope = encodeURIComponent(spaceId + "/" + documentId);
          const socket = new WebSocket(origin.replace(/^http/, "ws") + "/scopes/" + scope + "/document/ws?surface=" + encodeURIComponent(surfaceId), ["semio.session.v1", token]);
          sockets.push(socket);
          socket.binaryType = "arraybuffer";
          const signal = AbortSignal.any([phaseControl.signal, AbortSignal.timeout(15_000)]);
          if (socket.readyState === WebSocket.CONNECTING) await waitFor(socket, "open", () => true, signal);
          assert.equal(socket.readyState, WebSocket.OPEN);
          const frames: ReturnType<typeof decodeServerFrame>["frame"][] = [];
          const session = waitFor(socket, "message", (event) => {
            if (!(event instanceof MessageEvent) || !(event.data instanceof ArrayBuffer)) return undefined;
            const frame = decodeServerFrame(new Uint8Array(event.data)).frame;
            frames.push(frame);
            return "Session" in frame ? frame.Session : undefined;
          }, signal);
          const hash = plan.artifact.packSchemaHash.match(/../g).map((part: string) => Number.parseInt(part, 16));
          socket.send(encodeClientFrame({
            SocketHelloV1: { wire_version: 1, protocol_version: 1, schema: documentSchema, pack_schema_hash: hash, resume_token: null, frontier: null },
          }, "command"));
          assert.ok(await session, "The Hub accepted the editor socket and codec fingerprint.");
          const catchUp = new Set(frames.filter((frame) => "Commands" in frame).flatMap((frame) => frame.Commands.envelopes.map((entry) => entry.mutation_id)));
          return { socket, catchUp };
        }

        const documentPath = "/spaces/" + encodeURIComponent(spaceId) + "/documents/" + encodeURIComponent(documentId);
        const authorSocket = await openSurface(authorToken);
        const peerSocket = await openSurface(peerToken);
        async function withEditorClient<T>(writer: ReturnType<typeof hubFor>, label: string, use: (client: AcceptanceClient) => Promise<T>): Promise<T> {
          const delegated = await writer("POST", "/auth/agent-delegations", {
            schema: "semio.hub.auth.agent-delegation-create/v1",
            spaceId,
            agentLabel: "Acoustic acceptance " + label,
            audience: "edit",
            ttlSecs: 900,
          });
          assert.ok(delegated.token && delegated.delegationId);
          return withMcpDelegationCleanupV1(
            () => withDelegatedMcpClientSessionV1(original, phaseControl, { hubOrigin: origin, spaceId, token: delegated.token, scopes: mcpScopes() }, async (client) => {
              await client.request("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "semio-acoustic-hub-creation", version: "1" } });
              await client.notify("notifications/initialized", {});
              const opened = await client.call("artifact_open", { artifactId: documentId });
              assert.notEqual(opened.isError, true, "The author opened the document through MCP.");
              return use(client);
            }),
            async () => { await writer("POST", "/auth/agent-delegations/" + encodeURIComponent(delegated.delegationId) + "/revoke"); },
          );
        }

        async function readScene(client: AcceptanceClient) {
          const exported = await client.call("artifact_export", { artifactId: documentId, format: "artifact:native" });
          assert.notEqual(exported.isError, true, "The native scene port exports the edited room.");
          assert.equal(mcpJsonPathV1(exported.structuredContent, ["format"]), "artifact:native");
          const content = mcpJsonPathV1(exported.structuredContent, ["untrusted", "content", "contentBase64"]);
          assert.equal(typeof content, "string", "The export returns portable scene bytes.");
          const bytes = Buffer.from(String(content), "base64");
          assert.equal(bytes.length, mcpJsonPathV1(exported.structuredContent, ["contentBytes"]));
          const { scene } = decodeProjectFile(bytes);
          assert.deepEqual(scene, JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes)), "The natural file contains a bare room scene.");
          return scene;
        }

        const head = await hub("GET", documentPath);
        assert.ok(Number.isSafeInteger(head?.head_seq), "The document has a replication head.");
        const committed = new Set<string>();
        let nextHead = head.head_seq;
        for (const [actionIndex, { id, query, input }] of editorActions.entries()) {
          const writer = actionIndex % 2 === 1 ? hub : peerHub;
          const expected = nextHead;
          const signal = AbortSignal.any([phaseControl.signal, AbortSignal.timeout(90_000)]);
          const relayed = (socket: WebSocket) => waitFor(socket, "message", (event) => {
            if (!(event instanceof MessageEvent) || !(event.data instanceof ArrayBuffer)) return undefined;
            const frame = decodeServerFrame(new Uint8Array(event.data)).frame;
            return "Commands" in frame && frame.Commands.envelopes.length ? frame.Commands.envelopes.map((entry) => entry.mutation_id) : undefined;
          }, signal);
          const invoke = () => withEditorClient(writer, query, async (client) => {
            if (actionIndex === editorActions.length - 1) {
              const scene = await readScene(client);
              assert.deepEqual([scene.room.width, scene.room.depth, scene.room.height], [9, 7, 3.4]);
              assert.equal(scene.room.temperature, 30);
              assert.ok(scene.receivers.some((receiver: { id: string }) => receiver.id === "probe-listener"));
              const report = await client.call("artifact_export", { artifactId: documentId, format: "analysis:out" });
              assert.notEqual(report.isError, true, "The analysis media port exports the edited room as CSV.");
              assert.equal(mcpJsonPathV1(report.structuredContent, ["format"]), "analysis:out");
              const reportBase64 = mcpJsonPathV1(report.structuredContent, ["untrusted", "content", "contentBase64"]);
              assert.equal(typeof reportBase64, "string", "The analysis export returns portable CSV bytes.");
              const reportBytes = Buffer.from(String(reportBase64), "base64");
              assert.equal(reportBytes.length, mcpJsonPathV1(report.structuredContent, ["contentBytes"]));
              const rows = csvParse(new TextDecoder("utf-8", { fatal: true }).decode(reportBytes));
              assert.equal(rows.length, 14, "One source, two listeners and seven rows per pair.");
              for (const listener of ["receiver-1", "probe-listener"]) {
                const pair = rows.filter((row) => row.source_id === "source-1" && row.listener_id === listener);
                assert.deepEqual(pair.map((row) => row.frequency_hz), ["broadband", "125", "250", "500", "1000", "2000", "4000"]);
                assert.ok(Number(pair[4].sabine_rt60_s) > 0);
              }
              assert.ok(Math.abs(Number(rows[0].distance_m) - Math.sqrt(17)) < 1e-10, "The report reflects the saved source and listener positions.");
              const playback = await client.call("artifact_export", { artifactId: documentId, format: "playback:out" });
              assert.notEqual(playback.isError, true, "The playback port exports the edited room as a stereo impulse.");
              assert.equal(mcpJsonPathV1(playback.structuredContent, ["format"]), "playback:out");
              const waveBase64 = mcpJsonPathV1(playback.structuredContent, ["untrusted", "content", "contentBase64"]);
              assert.equal(typeof waveBase64, "string", "The playback export returns portable WAV bytes.");
              const wave = Buffer.from(String(waveBase64), "base64");
              assert.equal(wave.length, mcpJsonPathV1(playback.structuredContent, ["contentBytes"]));
              assert.equal(wave.toString("ascii", 0, 4), "RIFF");
              assert.equal(wave.toString("ascii", 8, 16), "WAVEfmt ");
              assert.equal(wave.readUInt16LE(20), 1, "The preview is integer PCM.");
              assert.equal(wave.readUInt16LE(22), 2, "Headphone playback has two independent channels.");
              assert.equal(wave.readUInt32LE(24), 24_000);
              assert.equal(wave.readUInt16LE(34), 16);
              assert.equal(wave.toString("ascii", 36, 40), "data");
              assert.equal(wave.readUInt32LE(40), 24_000 * 2 * 4, "Two seconds of stereo PCM.");
              assert.equal(wave.length, 44 + wave.readUInt32LE(40));
              let earlyDifference = 0, tailEnergy = 0;
              for (let frame = 0; frame < 24_000 * 2; frame++) {
                const left = wave.readInt16LE(44 + 4 * frame), right = wave.readInt16LE(46 + 4 * frame);
                if (frame < 240) earlyDifference += Math.abs(left - right);
                if (frame >= 2_400) tailEnergy += left * left + right * right;
              }
              assert.ok(earlyDifference > 0, "The saved off-axis source reaches the two ears differently.");
              assert.ok(tailEnergy > 0, "The saved room produces a late response.");
              const geometry = await client.call("artifact_export", { artifactId: documentId, format: "geometry:out" });
              assert.notEqual(geometry.isError, true, "The geometry media port exports the edited room as STL.");
              assert.equal(mcpJsonPathV1(geometry.structuredContent, ["format"]), "geometry:out");
              const geometryBase64 = mcpJsonPathV1(geometry.structuredContent, ["untrusted", "content", "contentBase64"]);
              assert.equal(typeof geometryBase64, "string", "The geometry export returns portable STL bytes.");
              const geometryBytes = Buffer.from(String(geometryBase64), "base64");
              assert.equal(geometryBytes.length, mcpJsonPathV1(geometry.structuredContent, ["contentBytes"]));
              const stl = new TextDecoder("utf-8", { fatal: true }).decode(geometryBytes);
              assert.ok(stl.startsWith("solid semio-acoustic-room-metres-z-up\n"));
              assert.ok(stl.endsWith("endsolid semio-acoustic-room-metres-z-up\n"));
              const vertices = Array.from(stl.matchAll(/^\s*vertex\s+(\S+)\s+(\S+)\s+(\S+)\s*$/gm), (match) => match.slice(1).map(Number));
              assert.equal(vertices.length, 36, "Twelve closed room-envelope triangles.");
              assert.deepEqual([0, 1, 2].map((axis) => Math.min(...vertices.map((vertex) => vertex[axis]))), [0, 0, 0]);
              assert.deepEqual([0, 1, 2].map((axis) => Math.max(...vertices.map((vertex) => vertex[axis]))), [9, 7, 3.4]);
              const imported = decodeRoomStl(Uint8Array.from(geometryBytes).buffer);
              assert.deepEqual([imported.room.width, imported.room.depth, imported.room.height], [9, 7, 3.4], "Studio imports the Hub-authored envelope.");
              const obj = await client.call("artifact_export", { artifactId: documentId, format: "geometry:obj" });
              assert.notEqual(obj.isError, true, "The OBJ media port exports the edited room.");
              assert.equal(mcpJsonPathV1(obj.structuredContent, ["format"]), "geometry:obj");
              const base64 = mcpJsonPathV1(obj.structuredContent, ["untrusted", "content", "contentBase64"]);
              assert.equal(typeof base64, "string", "The OBJ export returns portable file bytes.");
              const objBytes = Buffer.from(String(base64), "base64");
              assert.equal(objBytes.length, mcpJsonPathV1(obj.structuredContent, ["contentBytes"]));
              assert.ok(objBytes.toString("utf8").startsWith("# semio-acoustic-room-metres-z-up\n"));
              const objRoom = decodeRoomObj(Uint8Array.from(objBytes).buffer).room;
              assert.deepEqual([objRoom.width, objRoom.depth, objRoom.height], [9, 7, 3.4], "Studio imports the same Hub envelope from OBJ.");

            }
            const capabilities = await client.call("capabilities_search", { query, kind: ["mutation"] });
            const capabilityId = mcpJsonArrayV1(mcpJsonPathV1(capabilities.structuredContent, ["results"]))
              .map((entry) => String(mcpJsonPathV1(entry, ["capabilityId"]) ?? mcpJsonPathV1(entry, ["id"]) ?? ""))
              .find((candidate) => candidate.endsWith(id));
            assert.ok(capabilityId, "The trusted editor exposes " + id);
            const prepared = await client.call("action_prepare", { capabilityId, input });
            const handle = mcpJsonPathV1(prepared.structuredContent, ["preparedHandle"]);
            assert.equal(typeof handle, "string", "The author prepared " + id);
            assert.equal(mcpJsonPathV1(prepared.structuredContent, ["expectedRevision", "cursor"]), expected);
            const result = await client.call("action_invoke", { preparedActionHandle: handle });
            assert.equal(mcpJsonPathV1(result.structuredContent, ["status"]), "SUCCEEDED", id);
          });
          const [authorIds, peerIds] = await Promise.all([relayed(authorSocket.socket), relayed(peerSocket.socket), invoke()]);
          assert.equal(authorIds.length, 1, id + " produces one room edit.");
          assert.deepEqual(authorIds, peerIds, "Both authors received " + id);
          const [mutationId] = authorIds;
          assert.ok(mutationId && !committed.has(mutationId), "Each action produces a distinct edit.");
          committed.add(mutationId);
          nextHead = (await hub("GET", documentPath)).head_seq;
          while (nextHead < expected + 1 && !signal.aborted) {
            await delay(200, undefined, { signal });
            nextHead = (await hub("GET", documentPath)).head_seq;
          }
          assert.equal(nextHead, expected + 1);
        }
        const rejoined = await openSurface(peerToken);
        assert.ok([...committed].every((id) => rejoined.catchUp.has(id)), "A reconnect recovered the accepted edits.");
        const finalScene = await withEditorClient(peerHub, "export final room", readScene);
        assert.deepEqual(finalScene.sources.map(({ id }: { id: string }) => id), ["source-1"]);
        assert.deepEqual(finalScene.receivers.map(({ id }: { id: string }) => id), ["receiver-1"]);
        assert.deepEqual(finalScene.room.boundaries.left, [0.15, 0.25, 0.35, 0.45, 0.55, 0.65]);
        assert.equal(finalScene.room.relativeHumidity, 80);
        assert.equal(finalScene.room.airAbsorption, true);
        for (const socket of sockets.splice(0)) socket.close();
        await finishLocalHub(run);
        run = undefined;
        run = await start();
        await waitForReadiness(run, false, 30_000);
        const resumedToken = (await issueLocalCredential(run, peerProfile.profileId, "react-relay", 2)).capability;
        assert.ok(resumedToken);
        assert.equal((await hubFor(resumedToken)("GET", documentPath)).head_seq, nextHead);
        const resumed = await openSurface(resumedToken);
        assert.ok([...committed].every((id) => resumed.catchUp.has(id)), "An author recovered the accepted edits after Hub restart.");
        const restoredScene = await withEditorClient(hubFor(resumedToken), "export restored room", readScene);
        assert.deepEqual(restoredScene, finalScene, "The portable file contains the same room state after Hub restart.");
        console.log("Verified Acoustic room genesis, two editor sessions, room edits, relay, catch-up, and portable export after restart.");
      } finally {
        for (const socket of sockets) socket.close();
        if (run) await finishLocalHub(run);
      }
    }),
  );
}

if (import.meta.main) await receiveScriptProcessInvocation(process.env, verifyAcousticHubCreation);
