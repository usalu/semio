import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import { SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts";
import scopeSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🧬️schema/🔣️.json" with { type: "json" };
import { readMountedWgpuCatalogV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/🟦️.ts";
import { mountedCatalogGroupsV1, mountedGroupTags } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/groups.ts";
import { proveMountedWgpuPluginGroupsV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/wgpu.ts";
import fixtures from "./hub-live-index-cases.json" with { type: "json" };

const example = fixtures.find(row => "liveGeneration" in row && row.liveGeneration === 1);
assert(example);
const digest = "a".repeat(64);
const envelope = {
  schema: "semio.os.plugin-module-index/v1",
  generationId: digest,
  modules: example.ids.map(pluginId => ({
    pluginId, packageId: "semio:" + pluginId, version: "1.0.0", tags: (example.tags as Record<string, string[]>)[pluginId] ?? [],
    dependencies: (example.pins as Record<string, string>)[pluginId] ? [{ pluginId: "stdio", version: (example.pins as Record<string, string>)[pluginId] }] : [],
    componentSha256: digest, descriptorByteSha256: digest, receiptSha256: digest, dialectArtifactKinds: [],
    extendsPluginId: null, bundleSha256: digest, bundleByteLength: 100, entry: "plugin.mjs",
  })),
};
const index = validateTrustedPluginModuleIndexV1(envelope);
const expected = mountedCatalogGroupsV1(index);
const db = new Database(":memory:");
try {
  const memberIds = db.query(`select row ->> 'pluginId' id from (select value row from json_each(?1)) where exists
    (select 1 from json_each(row, '$.tags') where value = ?2) order by id`);
  assert.deepEqual(expected, mountedGroupTags.map(tag => ({
    tag, members: (memberIds.all(JSON.stringify(index.modules), tag) as { id: string }[]).map(row => row.id),
  })));
} finally {
  db.close();
}

const html = `<!doctype html><meta charset="utf-8"><div data-semio-os-ready></div>
<div data-semio-wgpu-accessibility></div><script>
const groups = ${JSON.stringify(expected)};
const root = document.querySelector("[data-semio-wgpu-accessibility]");
const prefix = "framework.marketplace/framework.marketplace.hub.";
const controls = new Map(), loaded = new Set();
const add = (name, action, key, role) => {
  const node = document.createElement("button");
  if (role) node.setAttribute("role", role);
  node.setAttribute("aria-label", name);
  if (key) node.dataset.nodeKey = key;
  node.onclick = action;
  root.append(node);
  return node;
};
const state = () => {
  for (const [id, control] of controls) control.setAttribute("aria-label", loaded.has(id) ? "Reload" : "Install");
};
const run = (tag, members, operation) => {
  const control = add("Cancel", () => {}, "shell.plugin-install.cancel");
  setTimeout(() => {
    if (location.search.includes("failure") && operation === "reload") {
      control.setAttribute("aria-label", "Dismiss");
      return;
    }
    for (const id of members) operation === "unload" ? loaded.delete(id) : loaded.add(id);
    state();
    control.remove();
    void fetch("/trace?tag=" + tag + "&operation=" + operation);
  }, 50);
};
const open = () => {
  refresh.remove();
  for (const id of new Set(groups.flatMap(group => group.members))) controls.set(id, add("Install", () => {}, prefix + "plugin." + id + "::row-action::0"));
  for (const row of groups) {
    for (const [index, operation] of ["load", "reload", "unload"].entries()) {
      const label = operation[0].toUpperCase() + operation.slice(1) + " group";
      const control = add(label, () => run(row.tag, row.members, operation), prefix + "groups." + row.tag + "::row-action::" + index);
      if (operation === "unload") row.unload = control;
    }
  }
  state();
  if (location.search.includes("window")) {
    let offset = 0;
    const nodes = [...controls.values()];
    const render = () => {
      for (const node of nodes) node.remove();
      for (const node of nodes.slice(offset, offset + 4)) root.append(node);
    };
    window.semioWgpuIntrospection = { dumpChrome: async () => JSON.stringify({hits:[{controlId:"framework.marketplace.scroll",rect:[0,0,500,500]}]}) };
    window.addEventListener("wheel", event => {
      offset = Math.max(0, Math.min(nodes.length - 4, offset + (event.deltaY < 0 ? -3 : 3)));
      render();
    });
    render();
  }
};
const market = add("Marketplace", () => {}, null, "tab");
const refresh = add("Refresh Hub list", () => {
  setTimeout(() => {
    const control = add("Cancel", () => {}, "shell.plugin-install.cancel");
    setTimeout(() => {
      if (location.search.includes("refresh-failure")) {
        control.setAttribute("aria-label", "Dismiss");
        return;
      }
      open();
      control.remove();
    }, 75);
  }, 150);
}, null, "treeitem");
</script>`;
let served = 0;
let reply: unknown = envelope;
const hubOrigin = "http://127.0.0.1:8282";
let scope = { hubOrigin, revision: digest, pluginIds: index.modules.map(row => row.pluginId) };
const trace: string[] = [];
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const url = new URL(request.url);
  if (url.pathname === scopeSchema.$defs.Policy.const.endpoint) return Response.json(scope);
  if (url.pathname === SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1) {
    if (served++ === 0) return new Response(null, { status: 503 });
    return Response.json(reply);
  }
  if (url.pathname === "/trace") {
    trace.push(url.searchParams.get("tag") + ":" + url.searchParams.get("operation"));
    return new Response(null, { status: 204 });
  }
  return new Response(html, { headers: { "Content-Type": "text/html" } });
} });
try {
  const signal = AbortSignal.timeout(120_000);
  assert.deepEqual(await readMountedWgpuCatalogV1(server.url, hubOrigin, index, signal), index);
  scope = { ...scope, hubOrigin: "http://127.0.0.1:9292" };
  await assert.rejects(readMountedWgpuCatalogV1(server.url, hubOrigin, index, signal), /unexpected Hub origin/u);
  scope = { ...scope, hubOrigin };
  reply = { ...envelope, generationId: "b".repeat(64) };
  await assert.rejects(readMountedWgpuCatalogV1(server.url, hubOrigin, index, signal), /unexpected Hub generation/u);
  reply = { ...envelope, modules: envelope.modules.filter(row => row.pluginId !== "stdio-bim") };
  await assert.rejects(readMountedWgpuCatalogV1(server.url, hubOrigin, index, signal), /complete scoped group roster/u);
  const executablePath = Bun.argv.find(arg => arg.startsWith("--browser-executable="))?.slice("--browser-executable=".length);
  if (executablePath) {
    await proveMountedWgpuPluginGroupsV1(server.url, expected, { executablePath, signal });
    assert.deepEqual(trace, expected.flatMap(row => ["unload", "load", "reload", "unload"].map(operation => row.tag + ":" + operation)));
    trace.length = 0;
    await proveMountedWgpuPluginGroupsV1(new URL("/?window", server.url), expected, { executablePath, signal });
    assert.deepEqual(trace, expected.flatMap(row => ["unload", "load", "reload", "unload"].map(operation => row.tag + ":" + operation)));
    await assert.rejects(proveMountedWgpuPluginGroupsV1(new URL("/?failure", server.url), expected.slice(0, 1), { executablePath, signal }), /must report progress and settle successfully/u);
    await assert.rejects(proveMountedWgpuPluginGroupsV1(new URL("/?refresh-failure", server.url), expected.slice(0, 1), { executablePath, signal }), /Refresh Hub list must report progress and settle successfully/u);
  }
  console.log("Mounted WGPU roster matched SQLite and refused stale or incomplete HTTP scope" + (executablePath ? "; Chromium exercised all five groups and a terminal error in the mirror fixture" : ""));
} finally {
  await server.stop(true);
}
