import type { ComponentSceneHostProps, World3dScene } from "@semio-tech/framework";
import { memo, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { KeptViewDocumentContext } from "../../../💾️kept-view/🟦️.ts";
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { World3dHost } from "../../🟦️.tsx";
import { World3dCameraSyncContext } from "../../🪟️window-view-store/🟦️.tsx";
import { lastPictureInstancesJsonV1, lastPictureSelectionJsonV1 } from "../../🖼️last-picture/🟦️.ts";

type Frame = Readonly<{ documentId: string; windowId: string; surfaceId: string; controllerId: string; scene: World3dScene }>;
const ignoreAction = (): void => {};

/** 🪟️ Renders a held World3d scene through the canonical host with only camera navigation enabled. */
export const World3dPictureWindowV1 = memo(function World3dPictureWindowV1({ documentId, windowId, surfaceId, controllerId, scene }: Frame) {
  const node = useMemo<ComponentSceneHostProps["node"]>(() => ({
    type: "componentScene", surfaceId, controllerId, componentKind: "world-3d",
    world3d: { ...scene, instancesJson: lastPictureInstancesJsonV1(scene.instancesJson), selectionJson: lastPictureSelectionJsonV1(scene.selectionJson) },
  }), [surfaceId, controllerId, scene]);
  return (
    <WindowInstanceIdContext.Provider value={windowId}>
      <KeptViewDocumentContext.Provider value={documentId}>
        <World3dCameraSyncContext.Provider value={false}>
          <World3dHost node={node} onAction={ignoreAction} />
        </World3dCameraSyncContext.Provider>
      </KeptViewDocumentContext.Provider>
    </WindowInstanceIdContext.Provider>
  );
});
