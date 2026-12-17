/** 🖱️ Replay ordered frame metadata through the actual Canvas2D input session. */
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";

type Case = {
  name: string;
  base: string;
  leading?: string | null;
  trailing?: string;
  patches?: unknown[];
  stale?: boolean;
  array?: boolean;
};
type Fixture = { layers: Record<string, unknown>; cases: Case[] };

(window as any).probeCanvasUtilityInput = async (fixture: Fixture) => {
  const committed = (key: string) => JSON.stringify([fixture.layers[key], fixture.layers.shape].filter(Boolean));
  const metadata = (id: string, utility: string | null) => ({ id, role: "meta", ...(utility === null ? {} : { utility }) });
  let layers = committed("select");
  let frame: { baseHash: string; overlayText: string } | undefined;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 32;
  document.body.appendChild(canvas);
  const camera = { x: 16, y: 16, zoom: 1 };
  const calls: string[] = [];
  const moves: number[][] = [];
  const session = new JsonLayersCanvasSession(() => layers, camera,
    (next, origin) => { if (origin === "gesture") moves.push([next.x, next.y]); },
    action => { calls.push(action); }, undefined, undefined, undefined, undefined, () => frame);
  await session.attachCanvas(canvas, 32, 32, 1);
  const results = [];
  for (const test of fixture.cases) {
    if (test.name === "reset-after-painted-pan") {
      layers = committed("pan");
      frame = undefined;
      session.renderFrame();
    }
    layers = committed(test.base);
    const baseHash = windowResourceTextDigest([layers]);
    const leading = test.leading === undefined ? [] : [metadata("leading", test.leading)];
    const trailing = test.trailing === undefined ? [] : [metadata("trailing", test.trailing)];
    const overlay = test.array ? trailing : {
      kind: "canvas-frame-v1", baseHash: test.stale ? "0000000000000000" : baseHash,
      leading, patches: test.patches ?? [], trailing,
    };
    frame = test.name === "reset-after-painted-pan" ? undefined : { baseHash, overlayText: JSON.stringify(overlay) };
    session.updateCamera(camera);
    calls.length = 0;
    moves.length = 0;
    session.pointerDown(10, 10, 0, false);
    session.pointerMove(16, 13);
    session.pointerUp(16, 13);
    for (let turn = 0; turn < 24; turn++) await Promise.resolve();
    results.push({ name: test.name, calls: [...calls], moves: [...moves] });
  }
  canvas.remove();
  return results;
};
