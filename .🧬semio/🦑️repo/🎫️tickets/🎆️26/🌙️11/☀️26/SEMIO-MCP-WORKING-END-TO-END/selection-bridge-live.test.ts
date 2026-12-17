import { test, expect } from "vitest";
import { renderHook, waitFor } from "@testing-library/react";
import { mkdtempSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { createDefaultShellState, useAgentBridge } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🟦️.tsx";
import fixture from "./selection-bridge-cases.json";

test.each(["published instances", "observed native windows"])("live MCP selection reads preserve focus with %s", async route => {
  const binary = process.env.SEMIO_CENSUS_NATIVE_BINARY;
  expect(binary).toBeTruthy();
  const ticket = resolve(import.meta.dirname);
  const checkout = resolve(ticket, "../../../../../../..");
  const workspace = mkdtempSync(join(ticket, "🗑️generated", "selection-bridge-"));
  const config = JSON.parse(readFileSync(join(checkout, ".mcp.json"), "utf8")).mcpServers.semio;
  const catalog = resolve(checkout, config.args[config.args.indexOf("--catalog") + 1]);
  const policy = config.args[config.args.indexOf("--operation-policy") + 1];
  const driver = join(policy, "..", "🏛️host-driver-policy.json");
  const transport = new StdioClientTransport({
    command: binary!,
    cwd: checkout,
    args: ["stdio", "--folder", workspace, "--scopes", "workspace.read,ui.observe,ui.control", "--operation-policy", policy, "--host-driver-policy", driver],
    env: { ...process.env, SEMIO_PLUGIN_CATALOG: catalog, S_AGENT_BRIDGE_DIR: workspace },
    stderr: "pipe",
  });
  const client = new Client({ name: "selection-census", version: "1.0.0" });
  try {
    await client.connect(transport);
    const offers = join(workspace, "offers");
    await waitFor(() => expect(readdirSync(offers)).toHaveLength(1), { timeout: 10_000 });
    const offer = JSON.parse(readFileSync(join(offers, readdirSync(offers)[0]), "utf8"));
    const usesInstanceRoster = route === "published instances";
    const initialState = {
      ...createDefaultShellState(),
      activeWindowId: fixture.activeWindowId,
      ...(!usesInstanceRoster && {
        observedWindows: fixture.reads.map(row => ({ windowId: row.windowId, kind: "document" })),
        selectionRoutesByWindow: Object.fromEntries(fixture.reads.map(row => [row.windowId, { instanceId: row.instanceId, ownerPluginId: "note" }])),
      }),
    };
    const hook = renderHook(() => useAgentBridge({
      config: offer,
      initialState,
      instances: usesInstanceRoster ? fixture.instances : [],
      onAppCommand(request) {
        expect(request.command.kind).toBe("readLocalInteraction");
        const row = fixture.reads.find(item => item.instanceId === request.instanceId)!;
        return [{
          kind: "localInteraction" as const,
          capture: {
            identity: { appInstanceId: Number(request.instanceId), generation: "1", revision: "1", documentRevision: "1", topologyRevision: "1" },
            state: { selection: { nodes: { ids: [row.selectedId], granularity: "object", anchorId: row.selectedId } }, activeMode: {}, activeGranularity: { nodes: "object" } },
          },
        }];
      },
    }));
    try {
      await waitFor(() => expect(hook.result.current.status).toBe("open"), { timeout: 8_000 });
      const template = await client.listResourceTemplates();
      expect(template.resourceTemplates.some(row => row.uriTemplate === "semio://ui/selection/{windowId}")).toBe(true);
      await waitFor(async () => {
        for (const row of fixture.reads) {
          const content = (await client.readResource({ uri: row.uri })).contents[0];
          const value = JSON.parse(String(content.text));
          expect(value).toMatchObject({
            windowId: row.windowId,
            activeWindowId: fixture.activeWindowId,
            selectionStatus: "available",
            untrusted: {
              schema: "semio.mcp.untrusted-content/v1",
              content: { instanceId: row.instanceId, capture: { state: { selection: { nodes: { ids: [row.selectedId] } } } } },
            },
          });
        }
      }, { timeout: 8_000 });
      expect(hook.result.current.shellState.activeWindowId).toBe(fixture.activeWindowId);
      const focused = await client.callTool({ name: "ui_focus", arguments: { windowId: fixture.focusTargetWindowId } });
      expect(focused.isError).not.toBe(true);
      expect(focused.structuredContent).toEqual({ ok: true, windowId: fixture.focusTargetWindowId });
      await waitFor(async () => {
        expect(hook.result.current.shellState.activeWindowId).toBe(fixture.focusTargetWindowId);
        const [previous, current] = fixture.reads;
        const active = (await client.readResource({ uri: "semio://ui/selection" })).contents[0];
        expect(JSON.parse(String(active.text))).toMatchObject({
          windowId: current.windowId,
          activeWindowId: current.windowId,
          untrusted: { content: { instanceId: current.instanceId } },
        });
        const exact = (await client.readResource({ uri: `semio://ui/selection/${previous.windowId}` })).contents[0];
        expect(JSON.parse(String(exact.text))).toMatchObject({
          windowId: previous.windowId,
          activeWindowId: current.windowId,
          untrusted: { content: { instanceId: previous.instanceId } },
        });
      }, { timeout: 8_000 });
    } finally {
      hook.unmount();
    }
  } finally {
    await client.close();
  }
}, 30_000);
