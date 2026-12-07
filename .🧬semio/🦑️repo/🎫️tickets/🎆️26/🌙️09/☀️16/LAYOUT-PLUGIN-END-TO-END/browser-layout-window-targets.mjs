/** 🪟️ Selects Layout's host window identities across the imported document's role switch. */
import { windowElementId } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🆔️element-identity/🟦️.ts";

export const editorApp = "s.layout.layout@1/*#editor";
export const viewerApp = "s.layout.layout@1/*#viewer";
export const editorPreviewKind = "layout-preview";
export const viewerPreviewKind = "layout-view-preview";
export const editorPreviewSuffix = "::" + editorPreviewKind;

export const attribute = (name, value) => "[" + name + "=" + JSON.stringify(value) + "]";

export function windowBody(windowId, windowKind, appId) {
  return attribute("data-surface-window-id", windowId) +
    attribute("data-surface-window-kind-id", windowKind) +
    attribute("data-surface-app-id", appId);
}

export function pairedViewerWindow(editorWindowId) {
  if (!editorWindowId.endsWith(editorPreviewSuffix) || editorWindowId === editorPreviewSuffix) {
    throw new Error("Expected the imported document's Editor Preview window");
  }
  return editorWindowId.slice(0, -editorPreviewSuffix.length) + "::" + viewerPreviewKind;
}

export function optionsToggle(windowId, action) {
  return windowElementId(windowId) + ".measures." + action;
}
