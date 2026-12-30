import * as React from "react";
import { createRoot } from "react-dom/client";
import { createMemoryStoragePort } from "@semio-tech/ui/modules/storage-port";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui/elements/ShellScope";
import { ShellMenuBar } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🍔️MenuBar/🟦️.tsx";

const items = ["open", "undo"].map((id, index) => ({ id, label: id, menu: { category: index ? "history" : "open" }, onSelect: () => {} }));
const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
createRoot(document.getElementById("root")!).render(<ShellScopeProvider scope={scope}><input id="before" aria-label="Before" /><ShellMenuBar items={items} app={null} locale="en" terminology="native" /><input id="after" aria-label="After" /></ShellScopeProvider>);
