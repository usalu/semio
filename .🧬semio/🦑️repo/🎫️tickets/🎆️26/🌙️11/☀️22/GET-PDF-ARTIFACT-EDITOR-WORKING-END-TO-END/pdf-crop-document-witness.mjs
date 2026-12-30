import contract from "./pdf-crop-document-cases.json" with { type: "json" };

const close = (left, right, tolerance) => Array.isArray(left) && left.length === 4 &&
  left.every((value, index) => Number.isFinite(value) && Math.abs(value - right[index]) <= tolerance);
const positive = value => Number.isSafeInteger(value) && value > 0;
const digest = value => typeof value === "string" && /^[a-f0-9]{64}$/u.test(value);

export const cropSteps = [
  "a below-minimum crop drag keeps Apply disabled",
  "dragging the crop enables Apply",
  "the pending crop shades outside the rectangle and leaves its interior unchanged",
  "a below-minimum retry preserves the pending crop without editing the PDF",
  "the exported PDF has the crop on page one and preserves all other pages",
  "the cropped geometry survives reopening and exporting again",
  "resetting the crop restores the whole page",
];

/** 📐️ Validates the independently read page boxes and binds them to the downloaded bytes. */
export function validCropFile(file, mode) {
  if (mode !== "cropped" && mode !== "reset") return false;
  const { readback } = file ?? {};
  if (!positive(file?.bytes) || !digest(file.sha256) || readback?.mode !== mode || readback.pages !== contract.pages ||
      readback.bytes !== file.bytes || readback.sha256 !== file.sha256 || !Array.isArray(readback.readers) ||
      readback.readers.length !== 2 || readback.readers[0]?.name !== "pypdf" || readback.readers[1]?.name !== "PyMuPDF") return false;
  const [first, second] = readback.readers;
  if (![first, second].every(reader => Array.isArray(reader.media) && reader.media.length === contract.pages &&
      Array.isArray(reader.crop) && reader.crop.length === contract.pages)) return false;
  return first.crop.every((box, index) => {
    const changed = index === 0 && mode === "cropped";
    const wanted = changed ? contract.crop : contract.media;
    const tolerance = changed ? contract.pointerTolerance : contract.exactTolerance;
    return close(first.media[index], contract.media, contract.exactTolerance) &&
      close(second.media[index], contract.media, contract.exactTolerance) &&
      close(box, wanted, tolerance) && close(second.crop[index], wanted, tolerance) &&
      close(second.crop[index], box, contract.exactTolerance);
  });
}

/** 🎛️ Verifies the real crop control, canvas sample, and all three file witnesses. */
export function validCropJourney(rows, locale) {
  if (!["en", "de"].includes(locale)) return false;
  const exact = step => rows.filter(row => row.step === locale + ": " + step);
  const items = cropSteps.map(exact);
  if (!items.every(group => group.length === 1 && group[0].pass === true)) return false;
  const indices = items.map(group => rows.indexOf(group[0]));
  if (indices.some((index, ordinal) => ordinal > 0 && index <= indices[ordinal - 1])) return false;
  const [disabled, enabled, preview, retry, saved, reopened, reset] = items.map(group => group[0].evidence);
  const rgb = value => Array.isArray(value) && value.length === 2 && value.every(sample => Number.isFinite(sample) && sample >= 0 && sample <= 255);
  const console = rows.filter(row => row.step === locale + " crop: no console errors beyond known noise");
  return disabled?.initiallyDisabled === true && disabled.smallDragDisabled === true && enabled?.becameEnabled === true &&
    rgb(preview?.base) && rgb(preview.preview) && preview.outsideChange === preview.base[0] - preview.preview[0] &&
    preview.insideChange === Math.abs(preview.base[1] - preview.preview[1]) &&
    preview.outsideChange >= 25 && preview.insideChange <= 8 && retry?.retryEnabled === true && retry.retryStable === true &&
    rgb(retry.preview) && rgb(retry.retryPreview) && retry.preview.every((value, index) => value === preview.preview[index] && Math.abs(value - retry.retryPreview[index]) <= 8) &&
    validCropFile(retry.beforeRetry, "reset") && validCropFile(retry.afterRetry, "reset") && validCropFile(saved, "cropped") &&
    saved.markerBefore?.count > 100 && saved.markerAfter?.count > 100 &&
    typeof reopened?.notice === "string" && reopened.notice.startsWith("shell.documentTransfer.file-opened|") &&
    validCropFile(reopened, "cropped") && validCropFile(reset, "reset") && console.length === 1 && rows.indexOf(console[0]) > indices.at(-1) &&
    console[0].pass === true && Array.isArray(console[0].evidence?.faults) && console[0].evidence.faults.length === 0;
}
