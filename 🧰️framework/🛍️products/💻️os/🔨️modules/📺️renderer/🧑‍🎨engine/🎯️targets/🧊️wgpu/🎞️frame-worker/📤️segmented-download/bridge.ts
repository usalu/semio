import { pluginHandleForBridge } from "../../🐚️plugin-bridge/🟦️.ts";
import type { WgpuPluginHandle } from "../../🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts";
import { attachWgpuDownloadDelivery } from "./🟦️.ts";
import { requestFault } from "../🧯️close-and-fault/🟦️.ts";

/** 📤️ Binds the worker file door once for eager, lazy and replacement handles. */
export function framePluginBridge(handle: WgpuPluginHandle) {
  attachWgpuDownloadDelivery(handle, requestFault);
  return pluginHandleForBridge(handle);
}
