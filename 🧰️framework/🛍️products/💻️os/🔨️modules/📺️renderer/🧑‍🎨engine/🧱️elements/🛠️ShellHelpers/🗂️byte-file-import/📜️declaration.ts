import type { AppDefinition } from "@semio-tech/framework";

export const BYTE_FILE_ABOVE_ARG = "fileReferenceAbove";

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>;
type ByteFileApp = Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }>;

const declaredCommands = (app: ByteFileApp | undefined) =>
  [...(app?.commands ?? []), ...(app?.modes ?? []).flatMap(mode => mode.commands ?? [])];
const declaredByteFileMaximum = (command: DeclaredCommand | undefined) => {
  const schema = command?.args?.find(arg => arg.id === BYTE_FILE_ABOVE_ARG)?.schema as { max?: number } | undefined;
  return typeof schema?.max === "number" ? schema.max : undefined;
};

const declaredFileCatalog = (command: DeclaredCommand | undefined) => {
  const marker = command?.args?.find(arg => arg.id === "fileCatalog")?.schema as { kind?: string; options?: readonly { value: string }[] } | undefined;
  const assets = command?.args?.find(arg => arg.id === "fileCatalogAssets")?.schema as { kind?: string } | undefined;
  const schema = marker?.options?.[0]?.value;
  return marker?.kind === "string" && marker.options?.length === 1 && assets?.kind === "string" &&
    typeof schema === "string" && schema.length > 0 && schema.length <= 100 ? schema : undefined;
};

/** 🎒️ Returns the manifest schema exclusively negotiated by this portable catalog picker action. */
export function fileCatalogSchemaV1(app: AppDefinition | undefined, action: string): string | undefined {
  return declaredFileCatalog(declaredCommands(app).find(entry => entry.id === action));
}

/** 🔎️ The size above which `action` takes a file by reference; `undefined` when it always takes its text. */
export function byteFileAboveV1(app: AppDefinition | undefined, action: string): number | undefined {
  return declaredByteFileMaximum(declaredCommands(app).find(entry => entry.id === action));
}

/** 🧾️ Whether a manifest advertises that its documents may contain browser byte-file references. */
export function appDeclaresByteFilesV1(app: ByteFileApp): boolean {
  return declaredCommands(app).some(command => declaredByteFileMaximum(command) !== undefined || declaredFileCatalog(command) !== undefined);
}
