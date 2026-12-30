import { createHash } from "node:crypto";
const expected = "6c43ec68cd2bcf658c522f488e0b5a96f8d2c6e9cee35f3ad06770a77cac9822";
const anchor = '      else if (failure instanceof Error && failure.message === "property.duplicate") setStatus("propertyDuplicate");';
const inserted = '      else if (failure instanceof Error && failure.message === "ifc.description.exchange-length") setStatus("error", locale === "de" ? "Die Beschreibung überschreitet nach STEP-Kodierung 32.767 Byte." : "Description exceeds 32,767 bytes after STEP encoding.");\n';
export function applyDescriptionLengthStatus(app) {
  if (createHash("sha256").update(app).digest("hex") !== expected) throw Error("Description status preimage changed");
  if (app.split(anchor).length !== 2) throw Error("Description status anchor changed");
  return app.replace(anchor, inserted + anchor);
}
