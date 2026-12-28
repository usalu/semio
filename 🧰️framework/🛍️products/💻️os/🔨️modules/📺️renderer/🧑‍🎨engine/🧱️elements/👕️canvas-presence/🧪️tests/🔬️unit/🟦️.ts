/** 🧪️ Canvas presence registry + overlay reduction smoke tests. */
import { describe, expect, it } from "vitest";
import isEqual from "lodash/isEqual";
import { createToolRegistersV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { focusedProgramKeyV1, programPresenceToolV1 } from "../../../🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import tools from "../🧫️fixtures/🛠️active-tools/🔣️.json";
import {
  clearLocalPresenceWindowViewV1,
  collectLocalPresenceWindowViewsV1,
  publishArtifactPresenceRosterV1,
  publishLocalPresenceWindowViewV1,
  publishLocalPresenceActorV1,
  localPresenceActorV1,
  artifactPresenceRosterV1,
  collectLocalPresenceTypingV1,
  localPresenceTypingFieldsV1,
  publishLocalPresenceTypingV1,
  subscribeLocalPresenceWindowViewsV1,
} from "../../🟦️.ts";
import { peersForWindow, canvasPointToScreen, orbitPointToScreen } from "@semio-tech/framework/replication";

describe("👕️canvas-presence registry", () => {
  it("collects throttled local window views per runtime key", () => {
    publishLocalPresenceWindowViewV1("doc-a", "w1", {
      windowId: "w1",
      space: "canvas",
      kind: { kind: "canvas", x: 1, y: 2, zoom: 1 },
      size: [100, 100],
      pointer: [3, 4, 0],
    });
    publishLocalPresenceWindowViewV1("doc-b", "w2", {
      windowId: "w2",
      space: "world",
      kind: { kind: "orbit", position: [0, 0, 1], target: [0, 0, 0], up: [0, 1, 0], fov: 45 },
      size: [200, 200],
    });
    expect(collectLocalPresenceWindowViewsV1("doc-a")).toHaveLength(1);
    expect(collectLocalPresenceWindowViewsV1("doc-a")[0]?.windowId).toBe("w1");
    clearLocalPresenceWindowViewV1("w1", "doc-a");
    expect(collectLocalPresenceWindowViewsV1("doc-a")).toHaveLength(0);
    clearLocalPresenceWindowViewV1("w2", "doc-b");
  });

  it("stores artifact roster for host overlays", () => {
    publishArtifactPresenceRosterV1("doc-a", [
      {
        actor: "peer-a",
        connectedAtMs: 1,
        views: [{ windowId: "w1", space: "canvas", kind: { kind: "canvas", x: 0, y: 0, zoom: 1 }, size: [10, 10], pointer: [5, 5, 0] }],
        interaction: { app_id: "drawing", domains: [{ domain: "layer", granularity: "stroke", selected: ["s1"], hovered: [] }] },
        color: 2,
        label: "Ada",
        activeTool: "brush",
      },
    ]);
    const roster = artifactPresenceRosterV1("doc-a");
    expect(roster).toHaveLength(1);
    const spec = peersForWindow(roster, "w1", "canvas", undefined, "self", 0);
    expect(spec.artifactPeers[0]?.actor).toBe("peer-a");
    expect(spec.artifactPeers[0]?.activeTool).toBe("brush");
    const screen = canvasPointToScreen({ x: 0, y: 0, zoom: 1 }, [100, 100], [5, 5]);
    expect(screen[0]).toBe(55);
    expect(screen[1]).toBe(55);
  });

  it("publishes the addressed app tool independently of the pointer, window and sibling shell", () => {
    const registers = createToolRegistersV1();
    const sibling = createToolRegistersV1();
    const changes: string[] = [];
    const stop = registers.subscribe(key => changes.push(key));
    const programs = tools.map(row => ({ pluginId: "plan", appId: "draw", instanceId: row.instance, spawnedId: row.spawned }));
    const spawned = programs.flatMap(p => p.spawnedId ? [{ ...p, id: p.spawnedId }] : []);
    const keys = programs.map(focusedProgramKeyV1);
    tools.forEach((row, i) => registers.forApp(keys[i]!).write(row.tool, null));
    for (const [i, row] of tools.entries()) {
      const session = { pluginId: "plan", app: { id: "draw" }, instanceId: row.instance };
      for (const window of row.windows) {
        publishLocalPresenceWindowViewV1("doc", window.id, { windowId: window.id, space: "canvas", kind: { kind: "canvas", x: 0, y: 0, zoom: 1 }, size: [10, 10] });
        const active = programPresenceToolV1(session, spawned, registers);
        expect(isEqual(active, row.expected)).toBe(true);
        expect(active).not.toBe(window.utility);
        expect(programPresenceToolV1(session, spawned, sibling)).toBeNull();
        clearLocalPresenceWindowViewV1(window.id, "doc");
      }
    }
    const first = registers.forApp(keys[0]!);
    first.write("stale", 0);
    first.write("draw", null);
    expect(changes).toEqual(keys.slice(0, 2));
    registers.retain(new Set([keys[1]!]));
    first.write("retired", null);
    expect(registers.read(keys[0]!)).toBeNull();
    stop();
    registers.forApp(keys[1]!).write(null, null);
    expect(changes).toEqual(keys.slice(0, 2));
  });

  it("publishes hub-admitted actor so overlays exclude self", () => {
    publishLocalPresenceActorV1("doc-a", "actor-self");
    expect(localPresenceActorV1("doc-a")).toBe("actor-self");
    expect(localPresenceActorV1("local")).toBeNull();
    publishArtifactPresenceRosterV1("doc-a", [
      {
        actor: "actor-self",
        connectedAtMs: 1,
        views: [{ windowId: "w1", space: "canvas", kind: { kind: "canvas", x: 0, y: 0, zoom: 1 }, size: [10, 10], pointer: [1, 1, 0] }],
      },
      {
        actor: "peer-b",
        connectedAtMs: 2,
        views: [{ windowId: "w1", space: "canvas", kind: { kind: "canvas", x: 0, y: 0, zoom: 1 }, size: [10, 10], pointer: [2, 2, 0] }],
      },
    ]);
    const roster = artifactPresenceRosterV1("doc-a");
    const selfActor = localPresenceActorV1("doc-a");
    expect(selfActor).toBe("actor-self");
    if (selfActor === null) throw new Error("expected hub-admitted local actor");
    const spec = peersForWindow(roster, "w1", "canvas", undefined, selfActor, 0);
    expect(spec.artifactPeers.map((peer) => peer.actor)).toEqual(["peer-b"]);
    publishLocalPresenceActorV1("doc-a", null);
    expect(localPresenceActorV1("doc-a")).toBeNull();
  });


  it("rejects __local__ placeholder so self-exclusion waits for hub actor", () => {
    publishLocalPresenceActorV1("doc-a", "__local__");
    expect(localPresenceActorV1("doc-a")).toBeNull();
    publishLocalPresenceActorV1("doc-a", "actor-real");
    expect(localPresenceActorV1("doc-a")).toBe("actor-real");
    publishLocalPresenceActorV1("doc-a", null);
    expect(localPresenceActorV1("doc-a")).toBeNull();
  });

  it("projects orbit world hit through local camera for 3D peer cursors", () => {
    const localOrbit = {
      position: [0, 0, 5] as const,
      target: [0, 0, 0] as const,
      up: [0, 1, 0] as const,
      fov: 45,
    };
    const screen = orbitPointToScreen(localOrbit, [1024, 768], [0.5, 0.25, 0]);
    expect(screen).not.toBeNull();
    expect(screen![0]).toBeGreaterThan(0);
    expect(screen![1]).toBeGreaterThan(0);
    publishLocalPresenceWindowViewV1("doc-a", "world-main", {
      windowId: "world-main",
      space: "world",
      kind: { kind: "orbit", position: [2, 3, 4], target: [0, 0, 0], up: [0, 1, 0], fov: 50 },
      size: [800, 600],
      pointer: [0.5, 0.25, 0],
      rayOrigin: [2, 3, 4],
    });
    const views = collectLocalPresenceWindowViewsV1("doc-a");
    expect(views[0]?.rayOrigin).toEqual([2, 3, 4]);
    clearLocalPresenceWindowViewV1("world-main", "doc-a");
  });


  it("publishes one pending typing run per text window, cut to the wire bound, beats on change and clears", () => {
    let beats = 0;
    const unsubscribe = subscribeLocalPresenceWindowViewsV1(() => (beats += 1));
    expect(localPresenceTypingFieldsV1("doc-t")).toEqual({});
    publishLocalPresenceTypingV1("doc-t", "writer.main", { deleted: "", insert: "hel" });
    publishLocalPresenceTypingV1("doc-t", "writer.main", { deleted: "", insert: "hel" });
    publishLocalPresenceTypingV1("doc-t", "query", { deleted: "x", insert: "ö".repeat(300) });
    const typing = collectLocalPresenceTypingV1("doc-t");
    expect(typing.map((run) => run.windowId)).toEqual(["query", "writer.main"]);
    expect([new TextEncoder().encode(typing[0]!.insert).length, typing[1]!.insert]).toEqual([256, "hel"]);
    expect(beats).toBe(2);
    expect(localPresenceTypingFieldsV1("doc-t")).toEqual({ typing });
    publishLocalPresenceTypingV1("doc-t", "query", null);
    publishLocalPresenceTypingV1("doc-t", "writer.main", null);
    publishLocalPresenceTypingV1("doc-t", "writer.main", null);
    expect([collectLocalPresenceTypingV1("doc-t"), beats]).toEqual([[], 4]);
    unsubscribe();
  });
});
