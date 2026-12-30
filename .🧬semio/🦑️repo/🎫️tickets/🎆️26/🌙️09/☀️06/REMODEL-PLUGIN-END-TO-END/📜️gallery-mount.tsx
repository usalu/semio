/** 🖼️ Mounts the production gallery from the shared fixture for its browser oracle. */
import React from "react";
import { createRoot } from "react-dom/client";
import { CanvasGalleryV1, canvasGalleryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️gallery/🟦️.tsx";
import { canvas2dLayerRecords, canvas2dManifestPicture, type Canvas2dLayerRecord } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts";
import fixture from "./🧫️gallery.json";

const host = document.getElementById("root");
if (!host) throw Error("Missing gallery host");
const run = (action: string, args: Record<string, unknown>) => {
  host.dataset.activation = JSON.stringify({ action, args });
  host.dataset.activations = String(Number(host.dataset.activations ?? 0) + 1);
};
const root = createRoot(host);
const cards = fixture.layers.filter(layer => layer.kind !== "gallery-preview");
const previews = fixture.layers.filter(layer => layer.kind === "gallery-preview");
const manifest = [{ id: "cards", content: "card-bodies", records: cards.length }, { id: "previews", content: "preview-bodies", records: previews.length }];
const contents = new Map<string, unknown>([["card-bodies", cards]]);
const held = new Map<string, readonly Canvas2dLayerRecord[]>();
function render() {
  const picture = canvas2dManifestPicture(manifest, contents, held);
  const gallery = canvasGalleryV1(canvas2dLayerRecords(picture.layersJson));
  if (!gallery) throw Error("Missing gallery");
  if (new URLSearchParams(location.search).has("navigation-budget")) {
    const source = gallery.items[0];
    const items = Array.from({ length: fixture.navigationBudget.items }, (_, index) => ({
      ...source, id: String(index), label: String(index), selected: index === 0, dataUrl: undefined,
    }));
    root.render(<CanvasGalleryV1 gallery={{ ...gallery, items }} run={run} />);
    return;
  }
  root.render(<CanvasGalleryV1 gallery={gallery} run={run} />);
}
window.addEventListener("gallery-test-previews", () => {
  contents.set("preview-bodies", previews);
  render();
});
render();
