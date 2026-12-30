/** 📜 Mounts the current table contract in the same bounded flex surface as a worksheet. */
import React from "react";
import { createRoot } from "react-dom/client";
import { ChromeAwareWindowScrollSurface } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🧱️window-chrome/🟦️.tsx";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";
import { surfaceContentLayout } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖼️surface-views/content-layout.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧪️conformance/🧩️component/📊️table/📸️snapshot.json";

const store = new UiDocumentStore(fixture.surface);
store.loadSnapshot(fixture as Parameters<typeof store.loadSnapshot>[0]);
createRoot(document.getElementById("sheet-root")!).render(
  <main className="flex h-screen min-h-0 flex-col overflow-hidden">
    <ChromeAwareWindowScrollSurface data-window-focus-boundary="" data-window-content-layout={surfaceContentLayout("table")} className="relative flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
      <UiNodeView store={store} id={fixture.root} context={{ store, onAction() {} }} />
    </ChromeAwareWindowScrollSurface>
  </main>,
);
