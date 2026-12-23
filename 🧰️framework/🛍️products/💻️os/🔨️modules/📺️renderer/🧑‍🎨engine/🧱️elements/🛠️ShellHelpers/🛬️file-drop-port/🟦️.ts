/** 🛬️ The file drop port: an app that declares the two hidden `fileDrop` arguments on a file import command takes files dropped onto one of its windows through that command, on the bounded, cancellable path of a picked file.
 *
 * @see {@link https://html.spec.whatwg.org/multipage/input.html#attr-input-accept The accept attribute} */
import type { AppDefinition, Effect } from "@semio-tech/framework";
import { offerPastedMediaV1, pastedMediaImportEffectV1 } from "../🖼️media-clipboard/🟦️.ts";

export const FILE_DROP_TYPES_ARG = "fileDrop";
export const FILE_DROP_BYTES_ARG = "fileDropBytes";
export const FILE_DROP_TEXT_ARG = "fileDropText";
/** 🎟️ The argument naming the file a drop holds for its import command. */
export const DROPPED_FILE_ARG = "droppedFile";

/** 🔌️ The import command that takes a dropped file, the extensions and media types it accepts, its byte limit and, when it takes the file text instead of a data URL, how it is read. */
export type FileDropPortV1 = Readonly<{ action: string; accept: readonly string[]; maximumBytes: number; readAs?: "text" }>;

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>;

/** 🎯️ Whether an accept list takes a file, by extension or by media type, ignoring case. */
export function acceptsDroppedFileV1(accept: readonly string[], file: Pick<File, "name" | "type">): boolean {
  const name = file.name.toLowerCase();
  const type = file.type.toLowerCase();
  return accept.some((entry) => (entry.startsWith(".") ? name.endsWith(entry.toLowerCase()) : type === entry.toLowerCase()));
}

/** 🔎️ The first command of an app that takes this dropped file, or undefined when the file belongs to Open File. */
export function fileDropPortV1(app: AppDefinition | undefined, file: Pick<File, "name" | "type">): FileDropPortV1 | undefined {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  for (const command of [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])]) {
    const types = command.args?.find((arg) => arg.id === FILE_DROP_TYPES_ARG)?.schema as { options?: readonly { value: string }[] } | undefined;
    const bytes = command.args?.find((arg) => arg.id === FILE_DROP_BYTES_ARG)?.schema as { max?: number } | undefined;
    const accept = types?.options?.map((option) => option.value) ?? [];
    if (typeof bytes?.max === "number" && acceptsDroppedFileV1(accept, file)) return { action: command.id, accept, maximumBytes: bytes.max, ...(command.args?.some((arg) => arg.id === FILE_DROP_TEXT_ARG) ? { readAs: "text" as const } : {}) };
  }
  return undefined;
}

/** 🛬️ Hands files dropped onto a window to its app's import commands, one after the other, and the rest to Open File; undefined when the app takes none of them. */
export function importDroppedFilesV1(app: AppDefinition, windowId: string, files: readonly File[], ports: Readonly<{ open: (file: File) => Promise<void>; dispatch: (action: { controllerId: string; action: string; args: Record<string, unknown> }) => Promise<unknown> }>): Promise<void> | undefined {
  const drops = files.map((file) => ({ file, port: fileDropPortV1(app, file) }));
  if (drops.every(({ port }) => port === undefined)) return undefined;
  return (async () => {
    for (const { file, port } of drops) {
      if (port === undefined) await ports.open(file);
      else await ports.dispatch({ controllerId: app.controllerId, action: port.action, args: { windowId, [DROPPED_FILE_ARG]: offerPastedMediaV1([file]) } });
    }
  })();
}

/** 📂️ The file-open effect that imports a dropped file as if it had been picked. */
export function droppedFileImportEffectV1(port: FileDropPortV1, file: File): Effect {
  return pastedMediaImportEffectV1({ action: port.action, mimeTypes: port.accept, maximumBytes: port.maximumBytes }, [file], undefined, port.readAs);
}
