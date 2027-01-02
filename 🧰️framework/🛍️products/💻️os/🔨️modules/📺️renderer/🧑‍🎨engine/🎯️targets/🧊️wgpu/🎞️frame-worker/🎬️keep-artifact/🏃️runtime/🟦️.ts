import { BrowserMediaRegistry } from "@semio-tech/framework-os/modules/renderer/engine/media/browser";
import { createWgpuPlaybackKeepV1 } from "../🟦️.ts";
import { requestHostIo } from "../../📦️assets-and-host-io/🟦️.ts";
import { bindings, typedMediaPlugins } from "../../🧵️state/🟦️.ts";

export const playbackKeep = createWgpuPlaybackKeepV1(typedMediaPlugins, (request, bytes, signal) => requestHostIo(request, bytes, signal));
export const mediaRegistry = new BrowserMediaRegistry(
  (pluginId) => typedMediaPlugins.get(pluginId),
  (slot, action, args) => {
    const dispatch = bindings?.semioWgpuDispatchMediaAction;
    if (!dispatch) throw new Error("browser-media.apply-unavailable");
    dispatch(JSON.stringify({ windowId: slot.windowId, controllerId: slot.controllerId, action, args }));
  },
  playbackKeep,
);
