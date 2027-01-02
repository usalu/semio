/** 🧭️ The Open file format catalog of the `s` product: the generated stdio format claims (`🤖️generated/stdio-format-claims.json`, produced by the `generate-stdio-format-claims` target of the `s` project) mapped to the dialect coordinate of each owner editor. */
import type { ShellHostPortsV1 } from "@semio-tech/framework-renderer-react";
import claims from "./🤖️generated/stdio-format-claims.json" with { type: "json" };

type PackageClaimV1 = Readonly<{ mainPartContentTypes: readonly string[]; dialects: readonly Readonly<{ artifactRef: string; namespace: string }>[] }>;
type FormatCatalogV1 = NonNullable<ShellHostPortsV1["formatCatalog"]>;
type RevisionClaimV1 = Readonly<{ kindId: string; artifactRef: string; sniff: Readonly<{ window: number; contains: readonly string[] }> | null }>;
type FormatClaimV1 = Readonly<{ kindId: string; shortId: string; aliases: readonly string[]; mimes: readonly string[]; extensions: readonly string[]; artifactRef: string; revisions?: readonly RevisionClaimV1[]; package?: PackageClaimV1 }>;

/** 🔬️ The Open file catalog port plus, for formats shared by several revisions, each revision's declared content check (owner first). */
export type SFormatCatalogV1 = FormatCatalogV1 & Readonly<{ revisionsOf(kindId: string): readonly Readonly<{ kindId: string; window: number; contains: readonly string[] }>[]; packageOf(kindId: string): PackageClaimV1 | undefined }>;

const formats: readonly FormatClaimV1[] = claims.formats;
const owners = new Map(formats.flatMap((format) => [[format.kindId, format.artifactRef] as const, ...(format.revisions ?? []).map((revision) => [revision.kindId, revision.artifactRef] as const)]));
const revisions = new Map(formats.map((format) => [format.kindId, (format.revisions ?? []).flatMap((revision) => (revision.sniff === null ? [] : [{ kindId: revision.kindId, window: revision.sniff.window, contains: revision.sniff.contains }]))]));

const IFC_HEADER_BYTES = 256 * 1024;
const IFC_HEADER_VALUE_NESTING = 64;
const ifcOwner = formats.find(({ artifactRef }) => artifactRef === "s.stdio.ifc@4/*");
const ifcCoordinates: ReadonlyMap<string, string> = new Map([
  ["IFC2X3", "s.stdio.ifc@2x3/*"],
  ["IFC4", "s.stdio.ifc@4/*"],
  ["IFC4X3_ADD2", "s.stdio.ifc@4x3/*"],
]);
const ifcKindsByCoordinate = new Map((ifcOwner?.revisions ?? []).map(({ kindId, artifactRef }) => [artifactRef, kindId]));

/** 🔬️ Identifies the exact registered edition from the mandatory Part 21 schema record. */
const ifcSchemaProbe = Object.freeze({
  headBytes: IFC_HEADER_BYTES,
  async inspect(head: Uint8Array, signal?: AbortSignal): Promise<string | null> {
    if (head.length > IFC_HEADER_BYTES) return null;
    const { readPart21Header } = await import("../../../🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/🟦️.ts");
    signal?.throwIfAborted();
    try {
      const header = readPart21Header(new TextDecoder().decode(head), {
        maxInputLength: IFC_HEADER_BYTES,
        maxDepth: IFC_HEADER_VALUE_NESTING + 1,
        maxWork: 2 * IFC_HEADER_BYTES,
        progress: () => { signal?.throwIfAborted(); return true; },
      });
      const [list, ...additional] = header.fileSchema;
      if (additional.length !== 0 || list?.kind !== "aggregate" || list.value.length !== 1) return null;
      const [identifier] = list.value;
      if (identifier?.kind !== "string") return null;
      const coordinate = ifcCoordinates.get(identifier.value);
      return coordinate === undefined ? null : ifcKindsByCoordinate.get(coordinate) ?? null;
    } catch {
      signal?.throwIfAborted();
      return null;
    }
  },
});

const packages = new Map(formats.flatMap((format) => (format.package === undefined ? [] : [[format.kindId, format.package] as const])));

/** 🪝️ Port the shell host reads for natural-file open; descriptors keep their declared extension order. `artifactRefOf` answers every revision kind id, so a sniffed revision routes to its own editor. */
export const S_FORMAT_CATALOG_V1: SFormatCatalogV1 = Object.freeze({
  descriptors: () => formats,
  artifactRefOf: (kindId: string) => owners.get(kindId),
  revisionsOf: (kindId: string) => revisions.get(kindId) ?? [],
  probeOf: (kindId: string) => kindId === ifcOwner?.kindId ? ifcSchemaProbe : undefined,
  packageOf: (kindId: string) => packages.get(kindId),
});

/** 🔀️ The catalog of a variant whose own editor owns one shared format: `kindId` routes to `artifactRef` instead of the stdio owner that is not loaded there (the sourcing curation editor owns the `.json` natural file). */
export function formatCatalogOwnedByV1(kindId: string, artifactRef: string): SFormatCatalogV1 {
  const reclaimed = formats.map((format) => (format.kindId === kindId ? { ...format, artifactRef } : format));
  const holders = new Map(reclaimed.map((format) => [format.kindId, format.artifactRef] as const));
  return Object.freeze({ ...S_FORMAT_CATALOG_V1, descriptors: () => reclaimed, artifactRefOf: (id: string) => holders.get(id) ?? owners.get(id) });
}
