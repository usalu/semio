/** 🏙️ The real World3d host over generated boxes: `?count=5000&shading=xray`. Built and run by `world-host-bench.sh`. */
import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { World3dHost } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx";
import { WindowInstanceIdContext } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

const query = new URLSearchParams(location.hash.slice(1));
const count = Number(query.get("count") ?? 1000), shading = query.get("shading") ?? undefined;
const side = Math.ceil(Math.sqrt(count));
const corner = (x: number, y: number, z: number) => [x - 0.5, y - 0.5, z];
const faces = [[[0, 0, 0], [0, 1, 0], [1, 1, 0], [1, 0, 0]], [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]], [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]], [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]], [[1, 1, 0], [0, 1, 0], [0, 1, 1], [1, 1, 1]], [[0, 1, 0], [0, 0, 0], [0, 0, 1], [0, 1, 1]]];
const normals = [[0, 0, -1], [0, 0, 1], [0, -1, 0], [1, 0, 0], [0, 1, 0], [-1, 0, 0]];
const data = (height: number) => ({
  positions: faces.flatMap((face) => face.flatMap(([x, y, z]) => corner(x!, y!, z! * height))),
  normals: normals.flatMap((normal) => [0, 1, 2, 3].flatMap(() => normal)),
  indices: faces.flatMap((_, at) => [0, 1, 2, 0, 2, 3].map((offset) => at * 4 + offset)),
  faceIds: faces.flatMap((_, at) => [at, at]),
  edgePositions: faces.flatMap((face) => [0, 1, 2, 3].flatMap((at) => [face[at]!, face[(at + 1) % 4]!].flatMap(([x, y, z]) => corner(x!, y!, z! * height)))),
});
const meshes = Array.from({ length: count }, (_, index) => ({ id: `box-${index}`, data: data(0.5 + (index % 7) * 0.2) }));
const instances = Array.from({ length: count }, (_, index) => ({ id: `box-${index}`, meshId: `box-${index}`, position: [(index % side) * 2 - side, Math.floor(index / side) * 2 - side, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], componentSource: { handle: `h${index}`, revision: "r" }, ...(query.has("tint") && index < 2 * side ? { tint: index < side ? "#0072b2" : "#d55e00" } : {}) }));
const modelling = query.has("section") ? { modellingOptions: { section: { origin: [0, 0, 0.4], normal: [0, 0, -1], cap: { tone: "warning" } } } } : {};

const counted = { draws: 0 };
for (const name of ["drawElements", "drawArrays", "drawElementsInstanced", "drawArraysInstanced"] as const) {
  const original = (WebGL2RenderingContext.prototype as any)[name];
  (WebGL2RenderingContext.prototype as any)[name] = function (this: WebGL2RenderingContext, ...args: unknown[]) { counted.draws += 1; return original.apply(this, args); };
}

const actions: string[] = [];
const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
const stage = document.getElementById("stage")!;
const started = performance.now();
createRoot(stage).render(
  createElement(ShellScopeProvider, { scope }, createElement(WindowInstanceIdContext.Provider, { value: "bench:1" }, createElement(World3dHost as never, {
    node: { type: "componentScene", surfaceId: "bench", controllerId: "bench", componentKind: "world-3d", world3d: { cameraJson: JSON.stringify({ position: [side * 1.8, -side * 1.8, side * 1.4], target: [0, 0, 0], zoom: 1, fov: 45 }), meshesJson: JSON.stringify(meshes), instancesJson: JSON.stringify(instances), selectionJson: JSON.stringify({ ids: ["box-1"], shading }), ...modelling } },
    onAction: (action: { action: string; args?: unknown }) => (actions.push(`${action.action} ${JSON.stringify(action.args ?? {}).slice(0, 90)}`), Promise.resolve()),
  }))),
);

const frame = () => new Promise<number>((resolve) => requestAnimationFrame(resolve));
const lines: string[] = [];
(async () => {
  const errors: string[] = [];
  addEventListener("error", (event) => errors.push(String(event.message)));
  let quiet = 0, draws = 0, last = performance.now(), shown = 0;
  while (quiet < 30 && performance.now() - started < 90000) {
    await frame();
    if (counted.draws === draws) quiet += 1;
    else { quiet = 0; shown = performance.now() - started; }
    draws = counted.draws;
  }
  const canvas = stage.querySelector("canvas");
  lines.push(`${count} boxes${shading ? ` (${shading})` : ""}: settled after ${shown.toFixed(0)} ms`);
  if (canvas) {
    const box = canvas.getBoundingClientRect();
    const at = (x: number, type: string, buttons: number) => canvas.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, pointerType: "mouse", button: 2, buttons, clientX: box.left + x, clientY: box.top + box.height / 2 }));
    at(box.width / 2, "pointerdown", 2);
    at(box.width / 2, "pointerup", 0);
    actions.length = 0;
    const press = (type: string, x: number, y: number, buttons: number) => canvas.dispatchEvent(new (type === "click" ? MouseEvent : PointerEvent)(type, { bubbles: true, cancelable: true, pointerId: 2, pointerType: "mouse", button: type === "pointermove" ? -1 : 0, buttons, clientX: box.left + x, clientY: box.top + y } as PointerEventInit));
    for (let tries = 0; tries < 400 && !actions.some((action) => action.startsWith("interactionSelect") || action.startsWith("worldPick") || action.startsWith("worldSelect")); tries += 1) {
      const x = 640 + (tries % 20) * 14, y = 470 + Math.floor(tries / 20) * 14;
      press("pointermove", x, y, 0);
      press("pointerdown", x, y, 1);
      press("pointerup", x, y, 0);
      press("click", x, y, 0);
      if (tries % 20 === 19) await frame();
    }
    await frame();
    lines.push(`  pick: ${actions.filter((action) => !action.startsWith("setCamera")).slice(-2).join(" ; ") || "no action"}`);
    at(box.width / 2, "pointerdown", 2);
    const times: number[] = [];
    const before = counted.draws;
    last = await frame();
    for (let step = 1; step <= 120; step += 1) {
      at(box.width / 2 + step * 3, "pointermove", 2);
      canvas.dispatchEvent(new WheelEvent("wheel", { bubbles: true, cancelable: true, deltaY: step % 20 < 10 ? 4 : -4, clientX: box.left + box.width / 2, clientY: box.top + box.height / 2 }));
      const now = await frame();
      times.push(now - last);
      last = now;
    }
    at(box.width / 2 + 360, "pointerup", 0);
    times.sort((a, b) => a - b);
    lines.push(`  orbit and zoom: median ${times[60]!.toFixed(1)} ms per frame, 95th percentile ${times[114]!.toFixed(1)} ms, ${((counted.draws - before) / 120).toFixed(0)} draw calls per frame`);
  } else lines.push(`  no canvas: ${stage.textContent?.slice(0, 200)}`);
  if (errors.length) lines.push(`  errors: ${errors.slice(0, 3).join(" | ")}`);
  document.getElementById("out")!.textContent = lines.join("\n");
  document.title = "done";
})();
