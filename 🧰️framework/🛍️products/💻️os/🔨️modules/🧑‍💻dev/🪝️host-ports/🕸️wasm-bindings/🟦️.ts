/**
 * 🕸️ The wasm engine packages of the page bound to the loader contract the React renderer declares: each package is imported when a surface first asks, so a page pays for the engines its documents use.
 * @see ../../../📺️renderer/🧑‍🎨engine/🧱️elements/🪪️WasmSessionLoader/🟦️.tsx
 */
import type { WasmBindingsV1 } from "@semio-tech/framework-renderer-react";
import { omittedEngineMessageV1 } from "../../⚙️engine/🧭️omission/🟦️.ts";

/** 🚫️ The loader of an engine this build does not include. */
const omitted = (engine: string) => (): Promise<never> => Promise.reject(new Error(omittedEngineMessageV1(engine)));

/** 🕸️ Surface, flow, editor and node-graph engines. */
export const WASM_BINDINGS_V1: WasmBindingsV1 = Object.freeze({
  surface: import.meta.env.VITE_SEMIO_WITHOUT_SURFACE ? omitted("surface") : () => import("@semio-tech/framework-surface-rs"),
  flow: import.meta.env.VITE_SEMIO_WITHOUT_FLOW ? omitted("flow") : async () => {
    const [core, browser] = await Promise.all([import("@semio-tech/flow-core"), import("@semio-tech/flow-core/🌐️flow-browser.js")]);
    return { core, browser };
  },
  editor: import.meta.env.VITE_SEMIO_WITHOUT_EDITOR ? omitted("editor") : () => import("@semio-tech/framework-editor-rs"),
  nodeGraph: import.meta.env.VITE_SEMIO_WITHOUT_GRAPH ? omitted("graph") : () => import("@semio-tech/framework-os-node-graph-rs/framework_os_node_graph.js"),
});
