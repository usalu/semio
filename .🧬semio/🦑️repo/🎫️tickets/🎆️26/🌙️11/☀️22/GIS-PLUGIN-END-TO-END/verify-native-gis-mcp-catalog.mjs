import { createInterface } from "node:readline";
import { spawn } from "node:child_process";
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { mkdtemp, rmdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { requestTimeoutMs, cancellationFrame, requestParams, matchingProgress, catalogDiscoveryTiming, catalogTargetArguments } from "./native-gis-smoke-timeout.mjs";
import { verifyNativeGisArtifact } from "./native-gis-artifact-smoke.mjs";
import { verifyNativeGisEdit, verifyNativeGisReopen } from "./native-gis-edit-smoke.mjs";
import { nativeGisCancelReason } from "./native-gis-cancel-reason.mjs";
import { NativeGisDependencyStoreWait, retryNativeGisComponentPreparation, retryNativeGisStartup, retryableNativeGisStartup } from "./native-gis-smoke-startup.mjs";

const [folder, catalog, ...options] = process.argv.slice(2);
const {runSmoke, delayMs, waitMs} = catalogDiscoveryTiming(options);

const edited = [];
let smokeWorkspace;

async function probe(reopen = false) {
  const args = ["dev", "mcp", "stdio", "os"];
  let smokeFolder;
  if (runSmoke) {
    assert(folder, "A ticket-generated parent folder is required for the disposable smoke");
    smokeFolder = reopen ? smokeWorkspace : await mkdtemp(join(resolve(folder), "native-gis-smoke-"));
    smokeWorkspace = smokeFolder;
    args.push("--folder", smokeFolder, "--no-bridge", "--scopes", "workspace.read,artifact.write,inference.execute");
  } else if (folder) {
    args.push("--folder", folder, "--scopes", "workspace.read");
  }
  if (catalog) args.push("--catalog", catalog);
  args.push(...catalogTargetArguments(catalog, options));
  const server = spawn("repo", args, {
    stdio: ["pipe", "pipe", "pipe"],
    env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_SERVICE_LAUNCHD: "off" },
  });
  const exited = new Promise(resolve => server.once("exit", resolve).once("error", resolve));
  const stdout = createInterface({ input: server.stdout });
  const requests = new Map();
  let id = 0;
  let warnings = 0;
  let childExit, stagingFailure, stageDiagnostic, exitCode = null, initialized = false, dependencyTimeout = false;
  const startupDiagnostics = new Set();
  const stderr = createInterface({ input: server.stderr });
  stderr.on("line", line => {
    const cancelReason = nativeGisCancelReason(line);
    if (cancelReason !== null) console.log(JSON.stringify({ event: "native-cargo-cancel", reason: cancelReason }));
    warnings += Number(/warn/i.test(line));
    if (line.startsWith("[semio-os-mcp] unavailable:")) {
      stagingFailure = new Error(line.replace("[semio-os-mcp] ", "semio-os-mcp is "));
    } else if (line.startsWith("[semio-os-mcp] ")) {
      stageDiagnostic = line;
    }
    dependencyTimeout ||= /workspace dependency store did not answer in time/i.test(line);
    if (/\[mcp registry\] skipping plugin/.test(line)) {
      const gis = /\b(?:gis|gismap|gisterrain)\b/i.test(line);
      startupDiagnostics.add(gis ? line.replace(/\/Users\/[^/\s]+/g, "<home>").slice(0, 550) : "registry skipped another plugin");
    }
    if (/unusable discovery root|gateway-only/i.test(line)) startupDiagnostics.add("catalog discovery unavailable");
    if ((waitMs > 0) && /\[semio-os-mcp\]|\[capacity\]|\[native-build\]|\[implementation\]|workspace dependency store did not answer|^A source file was edited by another process while this command loaded it \(|^SyntaxError: Export named /.test(line)) console.log(line.replace(/\/Users\/[^/\s]+/g, "<home>").slice(0, 360));
  });
  function closeRequests(failure) {
    childExit ??= failure;
    for (const request of requests.values()) {
      clearTimeout(request.timer);
      request.reject(childExit);
    }
    requests.clear();
  }
  server.on("error", closeRequests);
  server.stdin.on("error", error => { if (error.code !== "EPIPE") closeRequests(error); });
  server.on("close", (code, signal) => {
    exitCode = code;
    closeRequests(new Error("Native server exited " + (code ?? signal)));
  });
  stdout.on("line", line => {
    let response;
    try { response = JSON.parse(line); } catch { return; }
    if (response.method === "notifications/tools/list_changed") console.log(JSON.stringify({ event: "tools/list_changed" }));
    const progress = matchingProgress(response, requests);
    if (progress) console.log(JSON.stringify({ event: "native-mcp-progress", ...progress }));
    const request = requests.get(response.id);
    if (!request) return;
    requests.delete(response.id);
    clearTimeout(request.timer);
    if (response.error) request.reject(new Error(response.error.message));
    else request.resolve(response.result);
  });
  function request(method, params = {}) {
    if (childExit) return Promise.reject(childExit);
    const requestId = ++id;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        requests.delete(requestId);
        server.stdin.write(JSON.stringify(cancellationFrame(requestId)) + "\n");
        reject(new Error("No response to " + method + (params.name ? " " + params.name : "")));
      }, requestTimeoutMs(method, params, waitMs === Infinity));
      const wireParams = requestParams(method, params, requestId);
      requests.set(requestId, { resolve, reject, timer, progress: wireParams !== params });
      server.stdin.write(JSON.stringify({ jsonrpc: "2.0", id: requestId, method, params: wireParams }) + "\n");
    });
  }
  function notify(method) {
    server.stdin.write(JSON.stringify({ jsonrpc: "2.0", method }) + "\n");
  }
  function safeResult(result) {
    if (result.isError) throw new Error(result.content?.[0]?.text ?? "Tool returned an error");
    return result.structuredContent ?? JSON.parse(result.content?.[0]?.text ?? "{}");
  }
  try {
    const initialization = await request("initialize", {
      protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "gis-native-acceptance", version: "1" },
    });
    initialized = true;
    notify("notifications/initialized");
    const toolList = (await request("tools/list")).tools;
    console.log(JSON.stringify({ serverName: initialization.serverInfo?.name, protocol: initialization.protocolVersion, tools: toolList.length }));
    const call = (name, args) => {
      const invoke = () => request("tools/call", { name, arguments: args }).then(safeResult);
      if (!runSmoke || name !== "artifact_create") return invoke();
      return retryNativeGisComponentPreparation(() => {
        if (stagingFailure) throw stagingFailure;
        return invoke();
      }, {
        maximumMilliseconds: waitMs,
        intervalMilliseconds: Math.max(delayMs, 1000),
        report: retryAfterMs => console.log(JSON.stringify({ event: "gis-component-warming", retryAfterMs })),
      });
    };
    const discover = async () => {
      if (stagingFailure) throw stagingFailure;
      const availableTools = (await request("tools/list")).tools;
      if (!availableTools.some(tool => tool.name === "capabilities_search")) {
        console.log(JSON.stringify({ event: "catalog-warming", tools: availableTools.length }));
        return false;
      }
      const toolByName = new Map(availableTools.map(tool => [tool.name, tool]));
      const declarations = await call("inference_list", { inferenceSchema: "s.gis.gismap.inference", limit: 100 }).catch(error => ({ error: error.message }));
      const gisDeclarations = (declarations.declared ?? []).filter(row => row?.artifactKind?.startsWith("s.gis."));
      console.log(JSON.stringify({ declarationsOutputKeys: Object.keys(declarations), declarationTotal: declarations.total, hasNextPage: Boolean(declarations.nextCursor), gisDeclarations, declarationError: declarations.error }));
      const ownerSearch = await call("capabilities_search", { query: "source", owner: "gis", limit: 100 });
      console.log(JSON.stringify({ owner: "gis", query: "source", total: ownerSearch.total, matches: (ownerSearch.results ?? []).map(row => ({ id: row.id ?? row.capabilityId ?? row.toolId, artifactKind: row.artifactKind })) }));
      let found = 0;
      for (const [query, artifactKind] of [["map", "s.gis.gismap"], ["terrain", "s.gis.gisterrain"]]) {
        const search = await call("capabilities_search", { query, artifactKind, limit: 100 });
        const matches = (search.results ?? []).filter(row => row.artifactKind === artifactKind);
        console.log(JSON.stringify({ query, artifactKind, outputKeys: Object.keys(search), matches: matches.map(row => ({ id: row.id ?? row.capabilityId ?? row.toolId, type: row.kind })) }));
        if (!matches.length) continue;
        found += 1;
        const describeTool = toolByName.get("capabilities_describe");
        const required = describeTool?.inputSchema?.required ?? [];
        const key = ["capabilityId", "id", "toolId"].find(field => required.includes(field));
        const exactId = matches[0].id ?? matches[0].capabilityId ?? matches[0].toolId;
        if (key && exactId) {
          const details = await call("capabilities_describe", { [key]: exactId });
          if (runSmoke) {
            assert.equal(details.id, exactId);
            assert.equal(details.artifactKind, artifactKind);
          }
          console.log(JSON.stringify({ artifactKind, described: exactId, fields: Object.keys(details) }));
        } else {
          if (runSmoke) assert.fail("Missing capability describe contract for " + artifactKind);
          console.log(JSON.stringify({ artifactKind, describeRequired: required }));
        }
      }
      console.log(JSON.stringify({ scopedKindsFound: found, warnings, startupDiagnostics: [...startupDiagnostics] }));
      const mapInference = gisDeclarations.some(row => row.artifactKind === "s.gis.gismap" && row.inferenceSchema === "s.gis.gismap.inference" && row.payload);
      return found === 2 && (!runSmoke || mapInference);
    };
    const deadline = Date.now() + waitMs;
    let found = await discover();
    while (Date.now() < deadline && !found) {
      await new Promise(resolve => setTimeout(resolve, delayMs));
      found = await discover();
    }
    if (found && reopen) {
      for (const [artifactKind, artifactId, contentSha256] of edited) console.log(JSON.stringify({ disposableGisReopen: artifactKind, status: "passed", ...await verifyNativeGisReopen(call, artifactKind, artifactId, contentSha256) }));
    } else if (found && runSmoke) {
      const artifactKind = "s.gis.gismap";
      const inferenceSchema = "s.gis.gismap.inference";
      const artifactId = "gis-smoke-" + randomUUID();
      const context = await call("context_resolve", { locale: "en" });
      assert.equal(context.channel, "headless", "Disposable GIS smoke requires a headless workspace");
      for (const scope of ["registry.query", "artifacts.read", "artifacts.write", "jobs.spawn"]) assert(context.scopes?.includes(scope), "Missing disposable smoke scope " + scope);
      const map = await verifyNativeGisArtifact(call, artifactKind, artifactId);
      console.log(JSON.stringify({ disposableGisArtifact: artifactKind, status: "passed", ...map }));
      const terrainKind = "s.gis.gisterrain";
      const terrainArtifactId = "gis-terrain-smoke-" + randomUUID();
      const terrain = { artifactId: terrainArtifactId, ...await verifyNativeGisArtifact(call, terrainKind, terrainArtifactId) };
      console.log(JSON.stringify({ disposableGisArtifact: terrainKind, status: "passed", ...terrain }));
      const terrainId = terrain.artifactId;
      const terrainEdit = await verifyNativeGisEdit(call, terrainKind, terrainId, terrain.contentSha256);
      edited.push([terrainKind, terrainId, terrainEdit.afterSha256]);
      console.log(JSON.stringify({ disposableGisEdit: terrainKind, status: "passed", ...terrainEdit }));
      const inference = await call("inference_run", {
        inferenceSchema, artifactId, pluginId: "gis", revision: 0,
        documentGeneration: 0,
        cancellationId: artifactId + "-infer", workUnits: 1_000_000, maximumElapsedMilliseconds: 60_000,
        retainedPolicy: { maximumItems: 100_000, maximumCopyBytes: 16_777_216, maximumCapacityBytes: 16_777_216, maximumReleaseBytes: 16_777_216, maximumDepth: 128 },
      });
      assert.equal(inference.status, "SUCCEEDED");
      assert.equal(inference.complete, true);
      assert.equal(inference.pluginId, "gis");
      assert.equal(inference.inferenceSchema, inferenceSchema);
      const { positionCount, routeCount, regionCount, bounds } = inference.payload;
      assert.deepEqual({ positionCount, routeCount, regionCount }, { positionCount: 152, routeCount: 149, regionCount: 0 });
      assert.deepEqual(bounds, { lonMin: -120.6869, lonMax: 134.4018864, latMin: 33.8889228, latMax: 61.4977929 });
      const after = await call("artifact_open", { artifactId });
      assert.deepEqual(after.contentStamp, map.contentStamp);
      const job = await call("job_get", { jobId: inference.jobId });
      assert.equal(job.status, "SUCCEEDED");
      console.log(JSON.stringify({ disposableGisMap: "passed", contentStamp: map.contentStamp, positionCount, routeCount, regionCount, bounds, jobStatus: job.status }));
      const mapEdit = await verifyNativeGisEdit(call, artifactKind, artifactId, map.contentSha256);
      edited.push([artifactKind, artifactId, mapEdit.afterSha256]);
      console.log(JSON.stringify({ disposableGisEdit: artifactKind, status: "passed", ...mapEdit }));
    }
    return found;
  } catch (error) {
    if (runSmoke && retryableNativeGisStartup({code: exitCode, initialized, dependencyTimeout})) {
      if (smokeFolder && !reopen) await rmdir(smokeFolder).catch(() => undefined);
      throw new NativeGisDependencyStoreWait(error);
    }
    throw error;
  } finally {
    server.stdin.end();
    if (server.exitCode === null && server.signalCode === null) {
      const reap = setTimeout(() => server.kill("SIGTERM"), 5000);
      reap.unref();
    }
    if (runSmoke) await exited;
  }
}

const startSmoke = reopen => retryNativeGisStartup(() => probe(reopen), {maximumMilliseconds:waitMs === Infinity ? Infinity : 300_000,report: retryInMs => console.log(JSON.stringify({event:"native-mcp-startup-deferred",retryInMs}))});
const found = runSmoke ? await startSmoke(false) && await startSmoke(true) : await probe();
if (!found) process.exitCode = 1;
