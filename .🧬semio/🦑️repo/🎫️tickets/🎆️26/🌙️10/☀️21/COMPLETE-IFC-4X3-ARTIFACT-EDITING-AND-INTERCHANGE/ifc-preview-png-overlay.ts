function replace(source:string,before:string,after:string): string {
  if (source.split(before).length !== 2) throw Error("Preview PNG anchor: " + before.slice(0,100));
  return source.replace(before,after);
}

/** 🖼️ Adds export of the current committed IFC viewport raster. */
export function previewPngApp(source:string):string {
  const anchors=[
    ['saving: "Writing IFC",','saving: "Writing IFC", savingPreview: "Preparing PNG", downloadPreview: "Download view as PNG", previewPngError: "The view could not be saved as PNG.",'],
    ['saving: "IFC wird gespeichert",','saving: "IFC wird gespeichert", savingPreview: "PNG wird vorbereitet", downloadPreview: "Ansicht als PNG herunterladen", previewPngError: "Die Ansicht konnte nicht als PNG gespeichert werden.",'],
    ['| "applying" | "saving" | "undoing"','| "applying" | "saving" | "savingPreview" | "undoing"'],
    ['const saveZip = element<HTMLButtonElement>("export-zip");','const saveZip = element<HTMLButtonElement>("export-zip");\nconst downloadPreview = element<HTMLButtonElement>("download-preview");'],
    ['  saveZip.disabled = save.disabled;','  saveZip.disabled = save.disabled;\n  updatePreviewDownload();'],
    ['  saveZip.textContent = text.exportZip;','  saveZip.textContent = text.exportZip;\n  downloadPreview.textContent = text.downloadPreview;'],
    ['function scheduleDraw(): void {','function scheduleDraw(): void {\n  downloadPreview.disabled = true;'],
    ['        publish(result.value);\n        return;','        publish(result.value);\n        updatePreviewDownload();\n        return;'],
    ['      else showFrameProgress();\n    });','      else { showFrameProgress(); updatePreviewDownload(); }\n    });'],
    ['  showFrameProgress();\n};\n\nasync function operate','  showFrameProgress();\n  updatePreviewDownload();\n};\n\nasync function operate'],
    ['      else if (failure instanceof IfcZipError)','      else if (kind === "savingPreview") setStatus("previewPngError");\n      else if (failure instanceof IfcZipError)'],
    ['saveZip.onclick = () => saveModel(true);','saveZip.onclick = () => saveModel(true);\n\n'+downloadSource],
  ];
  for (const [before,after] of anchors) source=replace(source,before!,after!);
  return source;
}

/** ➕ Adds the localized viewport download control to the toolbar. */
export function previewPngHtml(source:string):string {
  const anchor='            </div>\n            <fieldset id="section-controls" hidden>';
  return replace(source,anchor,'              <button type="button" id="download-preview" disabled></button>\n'+anchor);
}

const downloadSource=`function updatePreviewDownload(): void {
  const shown = rendered;
  downloadPreview.disabled = !locale || !!operation || !!frame || !!pendingFrame ||
    !model || shown?.input.owner !== model || shown.view !== (model.typePreview?.view ?? placedPreview(model)) ||
    !shown.faces.length;
}

downloadPreview.onclick = () => {
  const current = model;
  if (!current || downloadPreview.disabled) return;
  const filename = nativeFilename(current.filename).replace(/\\.ifc$/i, "-view.png");
  void operate("savingPreview", async ({signal}) => {
    let abort: (() => void) | undefined;
    try {
      signal.throwIfAborted();
      const blob = await new Promise<Blob | null>((resolve, reject) => {
        abort = () => reject(signal.reason);
        signal.addEventListener("abort", abort, { once: true });
        canvas.toBlob(resolve, "image/png");
      });
      signal.throwIfAborted();
      if (!blob?.size || blob.type !== "image/png") throw Error("preview.png");
      download(blob, filename);
    } finally {
      if (abort) signal.removeEventListener("abort", abort);
    }
  });
};`;
