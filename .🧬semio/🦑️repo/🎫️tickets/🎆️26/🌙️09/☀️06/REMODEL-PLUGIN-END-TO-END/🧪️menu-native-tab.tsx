import * as React from "react";
import { createRoot } from "react-dom/client";
import { ContextMenuController } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🟦️.tsx";
import { uiDataLabel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎗️UiLabel/🟦️.tsx";

function Fixture() {
  const [open, setOpen] = React.useState(false);
  return <><input id="before" aria-label="Before" /><button id="owner" onClick={() => setOpen(true)}>Owner</button><input id="after" aria-label="After" /><ContextMenuController open={open} position={{ x: 40, y: 40 }} items={[{ id: "item", label: uiDataLabel("Item") }]} onOpenChange={setOpen} title={uiDataLabel("Actions")} /></>;
}
createRoot(document.getElementById("root")!).render(<Fixture />);
