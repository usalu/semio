/** 📦️ Projects the native PDF schema onto intrinsic owned byte arrays. */
import schema from "../🔣️.json" with { type: "json" };

export const ownedSnapshotSchema = { ...schema, $defs: { ...schema.$defs, PdfBytes: { type: "array", items: { type: "integer", minimum: 0, maximum: 255 } } } };
