/** 🧭️ The Open file format catalog of the `s` product: the generated stdio format claims (`🤖️generated/stdio-format-claims.json`, produced by the `generate-stdio-format-claims` target of the `s` project) mapped to the dialect coordinate of each owner editor. */
import type { ShellHostPortsV1 } from "@semio-tech/framework-renderer-react";
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework/actor/page";
import { SHARD_COMMAND_MAXIMUM_PAGES } from "@semio-tech/framework/actor/shard-client/wire";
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

/** 📦️ Prepares the single root IFC member before the shell selects its verified edition. */
/** 📦️ Prepares the registered text IFC member within the browser command envelope. */
async function prepareIfcPickedFile(file: File, signal: AbortSignal, progress: (completed: number, total: number) => void): ReturnType<NonNullable<FormatCatalogV1["preparePickedFile"]>> {
  if (!file.name.toLowerCase().endsWith(".ifczip")) return file;
  signal.throwIfAborted();
  const { openIfcZip, IfcZipError } = await import("../../../🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/ifc-zip.ts");
  try {
    const member = await openIfcZip(file, { signal, progress: (row) => {
      if (row.phase === "ifczip-model") progress(row.completed, row.total);
    } }, SHARD_COMMAND_MAXIMUM_PAGES * ACTOR_BYTE_PAGE_BYTES);
    signal.throwIfAborted();
    return new File([member.source], member.name, { type: "application/x-ifc", lastModified: file.lastModified });
  } catch (reason) {
    signal.throwIfAborted();
    return { kind: "refused", reason: reason instanceof IfcZipError && reason.reason === "size_limit" ? "file-too-large" : "content-mismatch" };
  }
}


const ifcZipExport: ReturnType<NonNullable<FormatCatalogV1["naturalExportTransportsOf"]>>[number] = Object.freeze({
  id: "ifczip",
  label: Object.freeze({ en: "Save IFCZIP", de: "IFCZIP speichern" }),
  prepare(rawFilename: string, signal: AbortSignal) {
    signal.throwIfAborted();
    const usable = /^.+\.ifc$/iu.test(rawFilename) && !rawFilename.startsWith("\uFEFF")
      && !/[\\/<>:"|?*\p{Cc}]/u.test(rawFilename) && new TextEncoder().encode(rawFilename).length <= 250;
    const member = usable ? rawFilename : "document.ifc";
    return {
      filename: member.slice(0, -4) + ".ifczip",
      mediaType: "application/zip",
      async wrap(sink) {
        signal.throwIfAborted();
        const { openSingleStoredZipMemberV1 } = await import("../../../../🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🧵️stream/🟦️.ts");
        signal.throwIfAborted();
        const writer = openSingleStoredZipMemberV1(member, undefined, 256 * 1024 * 1024);
        let started = false;
        let sealed = false;
        let retired = false;
        const live = () => {
          signal.throwIfAborted();
          if (retired) throw new Error("natural-file.transport-retired");
        };
        const write = async (chunk: Uint8Array) => {
          live();
          await sink.write(chunk);
          live();
        };
        return {
          async write(page) {
            live();
            if (sealed) throw new Error("natural-file.transport-sealed");
            writer.append(page);
            if (!started) {
              await write(writer.header);
              started = true;
            }
            await write(page);
          },
          async prepareClose() {
            live();
            for (const record of writer.finish()) await write(record);
            sealed = true;
          },
          async close() {
            live();
            if (!sealed) throw new Error("natural-file.transport-incomplete");
            await sink.close();
            retired = true;
          },
          async abort(reason) {
            if (retired) return;
            retired = true;
            await sink.abort(reason);
          },
        };
      },
    };
  },
});
const IFC_ZIP_EXPORT_TRANSPORTS = Object.freeze([ifcZipExport]);
const ifcExportKinds = new Set([...ifcCoordinates.values()].filter(coordinate => ifcKindsByCoordinate.has(coordinate)).map(coordinate => coordinate.slice(0, -2)));


const ifcHeaderPreview = Object.freeze({
  headBytes: 64 * 1024,
  async inspect(head: Uint8Array, signal?: AbortSignal) {
    signal?.throwIfAborted();
    const { IFC_FILE_PREVIEW_PROVIDER_V1 } = await import("../../../🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🚪️io/📰️header-preview/🟦️.ts");
    signal?.throwIfAborted();
    return IFC_FILE_PREVIEW_PROVIDER_V1.inspect(head);
  },
});
const ifcPreviewKinds = new Set(ifcKindsByCoordinate.values());

const packages = new Map(formats.flatMap((format) => (format.package === undefined ? [] : [[format.kindId, format.package] as const])));

/** 🪝️ Port the shell host reads for natural-file open; descriptors keep their declared extension order. `artifactRefOf` answers every revision kind id, so a sniffed revision routes to its own editor. */
export const S_FORMAT_CATALOG_V1: SFormatCatalogV1 = Object.freeze({
  descriptors: () => formats,
  naturalExportTransportsOf: ({ formatKind, extension, mediaType }) => ifcExportKinds.has(formatKind) && extension === ".ifc" && mediaType === "application/x-ifc" ? IFC_ZIP_EXPORT_TRANSPORTS : [],
  transportExtensions: Object.freeze([".ifczip"]),
  preparePickedFile: prepareIfcPickedFile,
  artifactRefOf: (kindId: string) => owners.get(kindId),
  revisionsOf: (kindId: string) => revisions.get(kindId) ?? [],
  previewOf: (kindId: string) => ifcPreviewKinds.has(kindId) ? ifcHeaderPreview : undefined,
  probeOf: (kindId: string) => kindId === ifcOwner?.kindId ? ifcSchemaProbe : undefined,
  packageOf: (kindId: string) => packages.get(kindId),
});

/** 🔀️ The catalog of a variant whose own editor owns one shared format: `kindId` routes to `artifactRef` instead of the stdio owner that is not loaded there (the sourcing curation editor owns the `.json` natural file). */
export function formatCatalogOwnedByV1(kindId: string, artifactRef: string): SFormatCatalogV1 {
  const reclaimed = formats.map((format) => (format.kindId === kindId ? { ...format, artifactRef } : format));
  const holders = new Map(reclaimed.map((format) => [format.kindId, format.artifactRef] as const));
  return Object.freeze({ ...S_FORMAT_CATALOG_V1, descriptors: () => reclaimed, artifactRefOf: (id: string) => holders.get(id) ?? owners.get(id) });
}
