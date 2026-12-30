/** 🧪️ Mounts Canvas2dHost with a block 2D shaped scene in a browser and records what it dispatches. */
import { createRoot } from "react-dom/client";
import { useCallback, useState } from "react";
import { Canvas2dHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx";
import { Canvas2dCameraSyncContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-owner/🟦️.ts";

import { WindowInstanceIdContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

const sent: unknown[] = [];
(window as unknown as { sent: unknown[] }).sent = sent;
const handles = [{ id: "a", x: -36, y: 0 }, { id: "b", x: 36, y: 0 }, { id: "c", x: 0, y: 36 }];

function layers(selected: readonly string[]): string {
  const moving = handles.filter((handle) => selected.includes(`handle:${handle.id}`));
  return JSON.stringify([
    { id: "block", role: "overlay", kind: "rectangle", x: -36, y: -36, width: 72, height: 72 },
    ...handles.map((handle) => ({ id: `handle:${handle.id}`, kind: "circle", role: "handle", x: handle.x - 4, y: handle.y - 4, width: 8, height: 8 })),
    { id: "block2d-interaction", role: "meta", hover: false, rightDragPans: true, pickSelect: true, localSelect: true, localDrag: "rectangle", pickDrag: "translateSelection", nudge: { step: 1, large: 10 }, pick: { domainId: "handle", granularity: "handle" } },
    ...(moving.length ? [{ id: "block2d-gumball", role: "meta", utility: "transform", gumball: { active: true, pivotLayer: [0, 0], bodies: moving.map((handle) => [handle.x - 4, handle.y - 4, 8, 8]), selectionIds: moving.map((handle) => `handle:${handle.id}`), config: { moveAxes: true, rotate: true, scaleAxes: false, scaleUniform: false } } }] : []),
  ]);
}

function Fixture() {
  const [selected, setSelected] = useState<readonly string[]>([]);
  const onAction = useCallback(({ action, args }: { readonly action: string; readonly args?: unknown }) => {
    sent.push({ action, args });
    if (action === "interactionSelect") setSelected((JSON.parse((args as { targets: string }).targets) as { id: string }[]).map((target) => target.id));
  }, []);
  return (
    <div style={{ position: "relative", width: "100%", maxWidth: 600, height: 400 }}>
      <WindowInstanceIdContext.Provider value="board">
      <Canvas2dCameraSyncContext.Provider value={true}>
        <Canvas2dHost
          node={{ type: "componentScene", surfaceId: "board", controllerId: "block2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 3, layersJson: layers(selected) } } as never}
          onAction={onAction}
        />
      </Canvas2dCameraSyncContext.Provider>
      </WindowInstanceIdContext.Provider>
      <div style={{ position: "absolute", top: 400, width: 1, height: 1600 }} />
    </div>
  );
}

createRoot(document.getElementById("root")!).render(<Fixture />);
