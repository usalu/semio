/** 🖼️ Paint mounted lane bytes with the real Canvas2d session in Chromium. */
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";

(window as any).probeMountedPair = async (input: any) => {
  const [oldLayers, oldSources] = input.old;
  const [newLayers, newSources] = input.new;
  let layers = JSON.stringify(oldLayers), sources = JSON.stringify(oldSources);
  const session = new JsonLayersCanvasSession(() => layers, {x:0,y:0,zoom:1}, () => {}, undefined, undefined, undefined, undefined, () => sources);
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 64;
  document.body.appendChild(canvas);
  await session.attachCanvas(canvas, 64, 64, 1);
  const pixel = () => Array.from(canvas.getContext("2d")!.getImageData(39, 40, 1, 1).data);
  const before = pixel();
  layers = JSON.stringify(newLayers); sources = JSON.stringify(newSources);
  session.syncLayersJson();
  await (session as any).preloadImages();
  session.renderFrame();
  return { before, after: pixel(), sameLayers: JSON.stringify(oldLayers) === JSON.stringify(newLayers), oldId: oldSources[0][0], newId: newSources[0][0] };
};
