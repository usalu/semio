/** 🧪️ Compare retained canvas frames with and without explicitly admitted immutable paths. */
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";

(window as any).probeStaticCache = async (cached: boolean, mounted = false) => {
  const NativePath = window.Path2D;
  let count = 0;
  (window as any).Path2D = class extends NativePath { constructor(...args: any[]) { super(...args as []); count++; } };
  const rectangle = (x: number) => [{kind:"move",to:[x,2]},{kind:"line",to:[x+8,2]},{kind:"line",to:[x+8,10]},{kind:"line",to:[x,10]},{kind:"close"}];
  const layers = [{id:"static",segments:rectangle(2),fill:{kind:"solid",color:[1,0,0,1]},clipRect:[0,0,30,20]}, {id:"edited",segments:rectangle(14),fill:{kind:"solid",color:[0,0,1,1]}}];
  const text = JSON.stringify(layers), hash = windowResourceTextDigest([text]);
  let overlay = JSON.stringify({kind:"canvas-frame-v1",baseHash:hash,leading:[],patches:[],trailing:[]});
  const canvas = document.createElement("canvas"); document.body.appendChild(canvas);
  const Session = JsonLayersCanvasSession as any;
  const session = new Session(() => text, {x:20,y:14,zoom:1}, () => {}, undefined, undefined, undefined, undefined, () => "[]", () => ({baseHash:hash,overlayText:overlay}), undefined, cached);
  try {
    await session.attachCanvas(canvas, 40, 28, 1);
    count = 0;
    session.renderFrame();
    const first = count;
    const pixels = () => Array.from(canvas.getContext("2d")!.getImageData(0,0,40,28).data);
    const before = pixels();
    overlay = JSON.stringify({kind:"canvas-frame-v1",baseHash:hash,leading:[],patches:[{id:"edited",transform:[1,0,0,1,1,0],segmentEdits:[{index:1,segment:{kind:"line",to:[24,2]}}]}],trailing:[]});
    session.renderFrame();
    const second = count - first, after = pixels();
    session.renderFrame();
    const third = count - first - second, repeated = pixels();
    if (!cached) {
      const current = session.readCurrentLayers();
      current[0].segments[1].to[0] = 4;
      session.renderFrame();
      return {first,second,third,before,after,repeated,mutated:pixels()};
    }
    if (mounted) {
      const current=session.readCurrentLayers();
      const segments=current[0].segments;
      const frozen=Object.isFrozen(segments) && Object.isFrozen(segments[1]) && Object.isFrozen(segments[1].to);
      const replacement=rectangle(2);
      current[0].segments=replacement;
      session.renderFrame();
      replacement[1]!.to![0]=4;
      session.renderFrame();
      return {first,second,third,before,after,repeated,frozen,replacedMutable:JSON.stringify(pixels())!==JSON.stringify(repeated)};
    }
    return {first,second,third,before,after,repeated};
  } finally { (window as any).Path2D = NativePath; canvas.remove(); }
};
