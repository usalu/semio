import { useState } from "react";
import { createRoot } from "react-dom/client";
import { ResizeHandles } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/↔️ResizeHandle/🟦️.tsx";

function ResizeWitness() {
  const [size, setSize] = useState(320);
  const [active, setActive] = useState(false);
  return <section aria-label="Details" data-active={active} style={{ position: "relative", width: size, height: 300, background: "#eef" }}>
    <output id="width">{size}</output>
    <ResizeHandles kind="pane" horizontal="left" label="Details" size={size} minSize={200} maxSize={600}
      onSizeChange={setSize} onActiveChange={setActive} />
  </section>;
}
createRoot(document.getElementById("app")!).render(<ResizeWitness />);
