/** 📦️ Projects the native PDF schema onto intrinsic owned byte arrays. */
import schema from "../🔣️.json" with { type: "json" };

function owned(value:unknown):unknown {
  if(Array.isArray(value))return value.map(owned);
  if(value===null||typeof value!=="object")return value;
  const row=value as Record<string,unknown>;
  if(row.type==="string"&&row.contentEncoding==="base64")return { $ref: "#/$defs/PdfBytes" };
  return Object.fromEntries(Object.entries(row).map(([key,item])=>[key,owned(item)]));
}

const projected=owned(schema) as typeof schema;
export const ownedSnapshotSchema = { ...projected, $defs: { ...projected.$defs, PdfBytes: { type: "array", items: { type: "integer", minimum: 0, maximum: 255 } } } };
