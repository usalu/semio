import { readPart21Header,type Part21Value } from "../../../../../../../../../../../🗄️stdio/📇️registry/🧬️contract/📐️part21/🟦️.ts";

export const IFC_FILE_PREVIEW_HEAD_BYTES_V1 = 64 * 1024;

type IfcHeaderPreviewV1 = Readonly<{
  schemas: readonly string[];
  name: string;
  timestamp: string;
  originatingSystem: string;
}>;

function displayText(field: Part21Value | undefined): string {
  if (field?.kind !== "string") return "";
  const safe = field.value.replace(/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/gu, " ").trim();
  return [...safe].slice(0, 240).join("");
}

/** 📰 Reads IFC metadata with the shared bounded Part 21 header parser. */
export function readIfcHeaderPreviewV1(bytes: Uint8Array): IfcHeaderPreviewV1 | null {
  if (bytes.length > IFC_FILE_PREVIEW_HEAD_BYTES_V1) return null;
  let header: ReturnType<typeof readPart21Header>;
  try {
    const text = new TextDecoder().decode(bytes);
    header = readPart21Header(text, { maxInputLength: IFC_FILE_PREVIEW_HEAD_BYTES_V1, maxWork: 256 * 1024, maxDepth: 16 });
  } catch {
    return null;
  }
  const [schemaList] = header.fileSchema;
  if (header.fileSchema.length !== 1 || schemaList?.kind !== "aggregate" || header.fileName.length !== 7) return null;
  const schemas = schemaList.value.map(schema => schema.kind === "string" ? schema.value.toUpperCase() : "");
  if (!schemas.length || schemas.length > 16 || schemas.some(schema => !/^IFC[A-Z0-9_]{1,37}$/u.test(schema))) return null;
  return {
    schemas: [...new Set(schemas)],
    name: displayText(header.fileName[0]),
    timestamp: displayText(header.fileName[1]),
    originatingSystem: displayText(header.fileName[5]),
  };
}

const labels = {
  schema: { en: "IFC schema", de: "IFC-Schema" },
  name: { en: "Model name", de: "Modellname" },
  timestamp: { en: "Export timestamp", de: "Exportzeitpunkt" },
  "originating-system": { en: "Originating software", de: "Erstellungssoftware" },
} as const;

/** 🧾 Provides localized picked-file metadata from the IFC header only. */
export const IFC_FILE_PREVIEW_PROVIDER_V1 = {
  headBytes: IFC_FILE_PREVIEW_HEAD_BYTES_V1,
  inspect(head: Uint8Array) {
    const header = readIfcHeaderPreviewV1(head);
    if (header === null) return null;
    const values = {
      schema: header.schemas.join(", "),
      name: header.name,
      timestamp: header.timestamp,
      "originating-system": header.originatingSystem,
    };
    return (Object.keys(values) as (keyof typeof values)[]).flatMap(id =>
      values[id] ? [{ id, label: labels[id], value: values[id] }] : [],
    );
  },
} as const;

const previewKinds = new Set([
  "s.stdio.ifc.standard.4.representation.document",
  "s.stdio.ifc.standard.2x3.representation.document",
  "s.stdio.ifc.standard.4x3.representation.document",
]);

/** 🏗️ Selects the bounded preview only for the published plain IFC format revisions. */
export function ifcPickedFilePreviewOfV1(kindId: string): typeof IFC_FILE_PREVIEW_PROVIDER_V1 | undefined {
  return previewKinds.has(kindId) ? IFC_FILE_PREVIEW_PROVIDER_V1 : undefined;
}
