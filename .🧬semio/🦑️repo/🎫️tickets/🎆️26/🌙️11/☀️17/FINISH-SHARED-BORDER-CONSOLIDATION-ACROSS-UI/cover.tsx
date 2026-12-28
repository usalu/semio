import { createRoot, useRef } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts";
import { useShellKeydown } from "@semio-tech/ui-react";
import { DocumentSwitchCoverV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.tsx";
import { createDocumentSwitchesV1, createOpeningStateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.ts";

const switches = createDocumentSwitchesV1();
const opening = createOpeningStateV1();
const locale = document.documentElement.lang;
function Editor({ primary }: { primary: boolean }) {
  const root = useRef<HTMLDivElement>(null);
  useShellKeydown(root, event => {
    if (event.key === "Escape") root.current!.dataset.key = "escape";
  });
  return <div ref={root} data-shell-id={primary ? "first" : "second"} style={{position:"relative", height:"100%", minWidth:0}}>
    <button id={primary ? "open" : "other"} onClick={() => {
      if (!primary) return;
      const task = switches.begin("Z".repeat(90));
      task.signal.addEventListener("abort", () => task.end());
    }}>{primary ? "A" : "B"}</button>
    {primary && <DocumentSwitchCoverV1 locale={locale} switches={switches} opening={opening} />}
  </div>;
}
createRoot(document.querySelector("main")!).render(<><Editor primary /><Editor primary={false} /></>);
