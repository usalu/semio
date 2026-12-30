import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./graph-lazy-pack.json" with { type: "json" };

test("the live graph sync lazily packs only the scene sent", () => {
  const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧭️wasm-graph-surface/🔶️window-instance-id/🟦️.tsx", "utf8");
  const memo = source.slice(source.indexOf("  const scenePack ="), source.indexOf("  const sceneRef ="));
  const sync = source.slice(source.indexOf("  const syncScene ="), source.indexOf("\n\n  const dispatch ="));
  const create = new Function("scene", "sceneRef", "sessionRef", "containerRef", "selectionReplies", "framedRef", "shownCamera", "openingGraphCameraV1", "followingGraphCameraV1", "sameGraphCameraV1", "sceneToSyncPack", "useMemo", "useCallback", new Bun.Transpiler({ loader: "ts" }).transformSync(memo + sync + "; return syncScene;"));
  const a = { id: "a", nodes: [{ id: "n" }], selection: [], viewport: { x: 0 } }, b = { id: "b", nodes: [{ id: "n" }], selection: [], viewport: { x: 0 } };
  const scenes = { a, b }, sceneRef = { current: a }, sessionRef: { current: any } = { current: null }, containerRef = { current: { getBoundingClientRect: () => ({ width: 10, height: 10 }) } }, framedRef = { current: {} };
  const sent: any[] = [], encoded: any[] = []; let opening = false, reply = false, previous: any, cached: any;
  const selectionReplies = { received: () => reply ? ["n", "missing"] : null };
  const encoder = (value: any) => { encoded.push(value); return JSON.stringify(value); };
  const useMemo = (factory: () => unknown, deps: unknown[]) => { if (previous !== deps[0]) { previous = deps[0]; cached = factory(); } return cached; };
  const render = (scene: typeof a) => { sceneRef.current = scene; return create(scene, sceneRef, sessionRef, containerRef, selectionReplies, framedRef, () => undefined, () => opening ? { x: 9 } : null, () => true, () => false, encoder, useMemo, (fn: unknown) => fn) as () => void; };
  const db = new Database();
  try {
    db.run("create table observed(step integer, encodes integer, sent integer)");
    for (const [i, step] of fixture.steps.entries()) {
      opening = step.opening; reply = step.reply;
      sessionRef.current = step.session === "ready" ? { syncFromScenePack: (bytes: string) => sent.push(JSON.parse(bytes)) } : step.session === "no-method" ? {} : null;
      render(scenes[step.scene as keyof typeof scenes])();
      db.run("insert into observed values (?, ?, ?)", [i, encoded.length, sent.length]);
    }
    const expected = db.query("select cast(key as integer) as step, json_extract(value, \"$.encodes\") as encodes, json_extract(value, \"$.sent\") as sent from json_each(?)").all(JSON.stringify(fixture.steps));
    const actual = db.query("select step, encodes, sent from observed order by step").all();
    expect(actual).toEqual(expected);
    expect(sent[0]).toEqual({ ...a, viewport: { x: 9 }, viewportFollows: true, selection: ["n"] });
    expect(sent[1]).toEqual({ ...a, viewport: { x: 9 }, viewportFollows: true });
    expect(sent[2]).toEqual({ ...a, selection: ["n"] });
    expect(sent.slice(3)).toEqual([a, a, b]);
    expect(encoded[3]).toBe(a); expect(encoded[4]).toBe(b);
  } finally { db.close(); }
});
