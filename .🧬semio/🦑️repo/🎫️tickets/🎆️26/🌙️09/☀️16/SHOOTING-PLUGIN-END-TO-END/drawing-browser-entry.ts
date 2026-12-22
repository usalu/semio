import { createElement } from "react";
import { createRoot } from "react-dom/client";
import { configureHostPorts, uiI18n, type IconRenderRequest } from "@semio-tech/ui-react";
import { IconRenderHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🟦️.tsx";
import { iconRenderPort } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";

export { iconRenderPort };

export async function mountIconPreview(container: HTMLElement, request: IconRenderRequest) {
  await uiI18n.changeLanguage("en");
  const restore = configureHostPorts({ iconRender: iconRenderPort });
  const root = createRoot(container);
  const update = (next: IconRenderRequest) => root.render(createElement(IconRenderHost, {
    node: {
      type: "componentScene", surfaceId: "draw-preview", controllerId: "draw-preview",
      componentKind: "icon-render", iconRender: { requestJson: JSON.stringify(next) },
    },
    onAction: () => {},
  }));
  update(request);
  return { update, close: () => { root.unmount(); restore(); } };
}
