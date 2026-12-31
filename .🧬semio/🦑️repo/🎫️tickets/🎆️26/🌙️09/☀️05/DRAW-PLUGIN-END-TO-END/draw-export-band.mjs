/** 📤️ Reads the shell's visible export rows and their associated cancellation and progress controls. */
export function readDocumentExportBandsV1(root = document) {
  return Array.from(root.querySelectorAll("[data-semio-document-export-band]")).flatMap(row => {
    const button = row.querySelector("button");
    const id = button?.id;
    const labelId = button?.getAttribute("aria-describedby");
    const label = labelId ? root.getElementById(labelId) : null;
    const progress = row.querySelector("progress");
    if (!id || !label || !row.contains(label) || !button.getClientRects().length || progress?.getAttribute("aria-labelledby") !== labelId) return [];
    return [{
      id,
      status: label.textContent?.trim() ?? "",
      progress: progress.getAttribute("value"),
      progressText: progress.getAttribute("aria-valuetext"),
      enabled: !button.disabled && button.getAttribute("aria-disabled") !== "true",
    }];
  });
}
