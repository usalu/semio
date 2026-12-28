import React from "react";
import { createRoot } from "react-dom/client";
import { PanelChromeTabBar } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📑️panel-chrome-tab-bar/🟦️.tsx";
import { Panel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx";
import { singleTreeLeaf } from "@semio-tech/ui/elements/PanelTabBar";

import { NavbarTrailingChromeSlot } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖥️fullscreen/🟦️.tsx";
import { shellNavbarTrailingEndWidthByRoot } from "@semio-tech/ui/modules/chrome-safe-area";

const root = createRoot(document.querySelector("main")!);
const tabs = [singleTreeLeaf({ id: "inspector", icon: () => null, name: "Inspector", tree: { sections: [] } })];
const render = (visible: boolean) => root.render(<>
  <PanelChromeTabBar anchor="top-right" tabs={tabs} visible={visible} onVisibleChange={render} activeTabPath={["inspector"]} onActiveTabPathChange={() => undefined} />
  <Panel anchor="top-right" tabBarHost="chrome" visible={visible} size={360} tabs={tabs} activeTabPath={["inspector"]} />
  <NavbarTrailingChromeSlot showFullscreenToggle={false} beforeFullscreen={<button>Chat</button>} />
</>);
Object.assign(window, { renderSemioChrome: render, readSemioTrailingWidth: () => shellNavbarTrailingEndWidthByRoot.get(document.documentElement) });
render(false);
