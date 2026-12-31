import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { CanvasGalleryV1, canvasGalleryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️gallery/🟦️.tsx";

const actions: { action: string; args: Record<string, unknown> }[] = [];
Object.assign(window, { galleryActions: actions });

function App() {
  const [excluded, setExcluded] = useState(false);
  const cards = Array.from({ length: 24 }, (_, index) => ({
    kind: "image", id: `stream:${index}`, label: `Photo ${index + 1}`,
    activate: { action: "setFrameCursor", args: { streamId: "stream", frameIndex: index } },
    quickAction: { label: index === 0 && excluded ? "Include" : "Exclude", action: "togglePhoto", args: { streamId: "stream", assetId: `asset-${index}` } },
  }));
  const gallery = canvasGalleryV1([{ kind: "meta", gallery: "All photos" }, ...cards])!;
  return <CanvasGalleryV1 gallery={gallery} run={(action, args) => {
    actions.push({ action, args });
    if (action === "togglePhoto" && args.assetId === "asset-0") setExcluded(value => !value);
  }} />;
}

createRoot(document.getElementById("root")!).render(<App />);
