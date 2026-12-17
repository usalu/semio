/** 🎨 Exercise the real isolated Canvas group painter and the wire's flat interpretation. */
import { drawSceneNode, paintCompositedLayers } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts";

(window as any).checkGroupPixels = ({ fixture, wire }: any) => {
  const size = fixture.size;
  const makeContext = () => {
    const canvas = document.createElement("canvas");
    [canvas.width, canvas.height] = size;
    const context = canvas.getContext("2d", { willReadFrequently: true });
    if (!context) throw Error("Canvas2D context unavailable");
    return context;
  };
  return fixture.cases.map((test: any, index: number) => {
    const render = (layers: any[]) => {
      const root = makeContext();
      const buffers: CanvasRenderingContext2D[] = [];
      paintCompositedLayers(root, layers, (context, layer) => drawSceneNode(context, layer, new Map()), depth =>
        buffers[depth] ??= makeContext());
      return test.sample.map(([x, y]: [number, number]) => [...root.getImageData(x, y, 1, 1).data]);
    };
    const decoded = wire[index];
    if (decoded.name !== test.name) throw Error("wire case order changed");
    const flat = test.layers.map(({ groups, ...layer }: any, layerIndex: number) => {
      if (decoded.layers[layerIndex].id !== layer.id) throw Error("wire layer order changed");
      return { ...layer, ...decoded.layers[layerIndex] };
    });
    return { name: test.name, isolated: render(test.layers), flat: render(flat) };
  });
};
