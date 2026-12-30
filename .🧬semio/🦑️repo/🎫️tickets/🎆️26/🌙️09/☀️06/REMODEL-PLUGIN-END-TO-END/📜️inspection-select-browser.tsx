import React from "react";
import { createRoot } from "react-dom/client";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";
import { registerShellActivityRoot } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🐚️shell-input/🟦️.ts";

const root = document.getElementById("root")!; registerShellActivityRoot(root);
const locale = (window as any).inspectionLocale as "en" | "de", store = new UiDocumentStore("inspection"), events: unknown[] = [];
const words = locale === "de" ? { label: "Punktfarben", photo: "Wie fotografiert", error: "Rückprojektionsfehler", views: "Anzahl Bilder" } : { label: "Point colours", photo: "As photographed", error: "Reprojection error", views: "Number of pictures" };
let revision = 0;
function show(value: string) {
  store.loadSnapshot({ surface: "inspection", revision: ++revision, layoutEpoch: 0n, root: 0, nodes: [{ id: 0, key: "remodeling-view-model.point-colours", component: { type: "select", appearance: "menu", value, placeholder: null, items: ["photo", "error", "views"].map(value => ({ value, label: words[value as keyof typeof words] })) }, children: [], disabled: false, activity: "idle", layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: words.label }, bindings: [{ trigger: "change", action: "setInspection", args: { field: "pointColours" }, capability: null }] }] } as any);
}
show("photo");
const context = { store, onAction: () => {}, onIntent: (intent: any) => { events.push(intent); show(intent.input); } };
createRoot(root).render(<UiNodeView store={store} id={0} context={context as any} />);
Object.assign(window, { inspectionFixture: { events: () => events } });
