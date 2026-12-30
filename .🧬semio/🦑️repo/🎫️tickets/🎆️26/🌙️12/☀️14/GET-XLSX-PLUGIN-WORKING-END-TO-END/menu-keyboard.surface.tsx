import React from "react";
import { createRoot } from "react-dom/client";
import { ContextMenuController } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx";
import { uiDataLabel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎗️UiLabel/🟦️.tsx";
import { BlockPalette } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx";

const root = document.querySelector<HTMLElement>("#control-root")!;
root.dataset.selected = "0";
const activate = () => { root.dataset.selected = String(Number(root.dataset.selected) + 1); };
createRoot(root).render(root.dataset.keyboardControl === "menu" ? (
  <ContextMenuController
    open
    closeOnSelect={false}
    position={{ x: 8, y: 48 }}
    onOpenChange={() => undefined}
    title={uiDataLabel("Worksheet")}
    items={[
      { id: "insert", label: uiDataLabel("Insert"), onSelect: activate },
      { id: "format", label: uiDataLabel("Format"), children: [{ id: "number", label: uiDataLabel("Number") }] },
    ]}
  />
) : (
  <BlockPalette
    palette={[{ blockKind: "text", label: "Text block", iconId: "text" }]}
    targetStepId="step"
    onAdd={activate}
  />
));
