/** 🛬️ The file drop port: an app that declares the two hidden `fileDrop` arguments on a file import command takes files dropped onto one of its windows through that command, on the bounded, cancellable path of a picked file.
 *
 * A command that also declares `fileDropSet` takes a set: every file of one drop that it accepts travels as one pick, in drop order, each with its position and the count. A dropped folder is expanded for such a command only, its files named by
 * their path from the folder; folder files the command does not accept are left out. A command that also declares `fileDropSetDocuments` names which of its types are documents: of several in one set it takes the one with the shallowest path,
 * then the first by name. One notice says which that is, how many other documents and how many left-out folder files there were. A command that declares `fileDropPick` asks a chooser for one file at a time and therefore never takes a set.
 *
 * A bounded model port that declares `fileModelSetAsGlb` or `fileObjSetAsGlb` also takes dropped companions with the corresponding primary model.
 *
 * @see {@link https://wicg.github.io/entries-api/ Entries API}
 * @see {@link https://html.spec.whatwg.org/multipage/input.html#attr-input-accept The accept attribute} */
import type { AppDefinition, Effect } from "@semio-tech/framework";
import { localizedTextsV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { declaresModelFileSetV1, isModelFileSetCompanionV1, MAXIMUM_GLTF_SET_BYTES, declaresObjFileSetV1, isObjFileSetCompanionV1, MAXIMUM_OBJ_SET_BYTES } from "../🧊️model-file/🟦️.ts";
import { offerPastedMediaV1, pastedMediaImportEffectV1 } from "../🖼️media-clipboard/🟦️.ts";

export const FILE_DROP_TYPES_ARG = "fileDrop";
export const FILE_DROP_BYTES_ARG = "fileDropBytes";
export const FILE_DROP_TEXT_ARG = "fileDropText";
/** 🧭️ The argument a command declares when it takes a dropped file over the route of the file chooser: the command is dispatched, and the file answers the chooser it asks for. */
export const FILE_DROP_PICK_ARG = "fileDropPick";
/** 🧺️ The hidden number argument that makes a port take a set; its maximum is the byte limit of the whole set. */
export const FILE_DROP_SET_ARG = "fileDropSet";
/** 📑️ The hidden choice argument that names which entries of a set port are documents, of which a set is opened as one. */
export const FILE_DROP_SET_DOCUMENTS_ARG = "fileDropSetDocuments";
/** 🎟️ The argument naming the file a drop holds for its import command. */
export const DROPPED_FILE_ARG = "droppedFile";

/** 🔌️ The import command that takes a dropped file, the extensions and media types it accepts, its byte limit and, when it takes the file text instead of a data URL, how it is read. A `picked` command asks for the file itself, as a file chooser. A port that takes a set has the byte limit of one set and names the entries that are documents. */
export type FileDropPortV1 = Readonly<{ action: string; accept: readonly string[]; maximumBytes: number; readAs?: "text"; picked?: true; maximumSetBytes?: number; documents?: readonly string[] }>;

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>;

function declaredFileCommandsV1(app: AppDefinition | undefined): readonly DeclaredCommand[] {
  const declared = app as Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }> | undefined;
  return [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])];
}

function fileSetMaximumBytesV1(command: DeclaredCommand): number | undefined {
  if (command.args?.some(arg => arg.id === FILE_DROP_PICK_ARG)) return undefined;
  const schema = command.args?.find(arg => arg.id === FILE_DROP_SET_ARG)?.schema as { max?: number } | undefined;
  const limit = schema?.max;
  return typeof limit === "number" && Number.isSafeInteger(limit) && limit >= 0 ? limit : undefined;
}

/** 🗂️ The shared chooser and drop bound for a command that declares distinct document entries. */
export function droppedDocumentSetLimitV1(app: AppDefinition | undefined, action: string): number | undefined {
  const commands = declaredFileCommandsV1(app);
  for (const command of commands) {
    if (command.id !== action) continue;
    const documents = command.args?.find(arg => arg.id === FILE_DROP_SET_DOCUMENTS_ARG)?.schema as { options?: unknown } | undefined;
    const limit = fileSetMaximumBytesV1(command);
    if (limit !== undefined && limit > 0 && Array.isArray(documents?.options) && documents.options.length > 0) return limit;
  }
  return undefined;
}

/** 🎯️ Whether an accept list takes a file, by extension or by media type, ignoring case. */
export function acceptsDroppedFileV1(accept: readonly string[], file: Pick<File, "name" | "type">): boolean {
  const name = file.name.toLowerCase();
  const type = file.type.toLowerCase();
  return accept.some((entry) => (entry.startsWith(".") ? name.endsWith(entry.toLowerCase()) : type === entry.toLowerCase()));
}

/** 🔎️ The first command of an app that takes this dropped file, or undefined when the file belongs to Open File. */
export function fileDropPortV1(app: AppDefinition | undefined, file: Pick<File, "name" | "type">): FileDropPortV1 | undefined {
  for (const command of declaredFileCommandsV1(app)) {
    const types = command.args?.find((arg) => arg.id === FILE_DROP_TYPES_ARG)?.schema as { options?: readonly { value: string }[] } | undefined;
    const bytes = command.args?.find((arg) => arg.id === FILE_DROP_BYTES_ARG)?.schema as { max?: number } | undefined;
    const accept = types?.options?.map((option) => option.value) ?? [];
    const picked = command.args?.some((arg) => arg.id === FILE_DROP_PICK_ARG) === true;
    const maximumSetBytes = fileSetMaximumBytesV1(command);
    const documents = maximumSetBytes === undefined ? undefined : (command.args?.find((arg) => arg.id === FILE_DROP_SET_DOCUMENTS_ARG)?.schema as { options?: readonly { value: string }[] } | undefined);
    if (typeof bytes?.max === "number" && acceptsDroppedFileV1(accept, file)) return { action: command.id, accept, maximumBytes: bytes.max, ...(command.args?.some((arg) => arg.id === FILE_DROP_TEXT_ARG) ? { readAs: "text" as const } : {}), ...(picked ? { picked: true as const } : {}), ...(maximumSetBytes === undefined ? {} : { maximumSetBytes }), ...(documents?.options === undefined ? {} : { documents: documents.options.map((option) => option.value) }) };
  }
  return undefined;
}

type DroppedPickOwner = Readonly<{ pluginId: string; instanceId: number; inputSeq: number | null }>;
const heldPicks = new Map<string, { file: File | null }>();
const pickKey = (owner: DroppedPickOwner) => JSON.stringify([owner.pluginId, owner.instanceId, owner.inputSeq]);

/** 🤲️ Lends one drop to the exact program action until its picker receives it or the action settles. */
export async function withDroppedPickV1<T>(owner: DroppedPickOwner, file: File, run: () => Promise<T>): Promise<T> {
  const key = pickKey(owner);
  if (owner.inputSeq === null || heldPicks.has(key)) throw new Error("file-drop.pick-owner");
  heldPicks.set(key, { file });
  try { return await run(); }
  finally { heldPicks.delete(key); }
}

/** 🪪️ Whether this request belongs to a dropped-file action. */
export function hasDroppedPickV1(owner: DroppedPickOwner): boolean {
  return heldPicks.has(pickKey(owner));
}

/** 🤝️ Takes the file once. A repeated request for the same drop does not open a chooser. */
export function takeDroppedPickV1(owner: DroppedPickOwner): File | null | undefined {
  const slot = heldPicks.get(pickKey(owner));
  if (slot === undefined) return undefined;
  const file = slot.file;
  slot.file = null;
  return file;
}

/** 🌳️ Whether an app has a port that takes a set, so that a folder dropped on it is worth reading. */
export function takesDroppedSetV1(app: AppDefinition | undefined): boolean {
  const commands = declaredFileCommandsV1(app);
  if (commands.some(command => command.args?.some(arg => arg.id === FILE_DROP_SET_ARG) === true && !command.args.some(arg => arg.id === FILE_DROP_PICK_ARG))) return true;
  return ["model.gltf", "model.obj"].some(name => {
    const primary = { name, type: "" };
    const port = fileDropPortV1(app, primary);
    return port !== undefined && takesModelCompanionsV1(app, port, primary);
  });
}

function takesModelCompanionsV1(app: AppDefinition | undefined, port: FileDropPortV1, file: Pick<File, "name">): boolean {
  if (port.picked || port.readAs !== undefined || port.maximumSetBytes !== undefined) return false;
  const name = file.name.toLowerCase();
  return name.endsWith(".gltf") && declaresModelFileSetV1(app, port.action) || name.endsWith(".obj") && declaresObjFileSetV1(app, port.action);
}

/** 🔐️ Whether the declared drop action may receive this member with the first file. */
export function acceptsDroppedSetMemberV1(app: AppDefinition, port: FileDropPortV1, first: File, file: File): boolean {
  const direct = fileDropPortV1(app, file);
  return direct === undefined
    ? takesModelCompanionsV1(app, port, first) && (first.name.toLowerCase().endsWith(".obj") ? isObjFileSetCompanionV1(file) : isModelFileSetCompanionV1(file))
    : direct.action === port.action;
}

/** 📐️ The tighter applicable limit when a drop contains selected model companions. */
export function droppedSetMaximumV1(app: AppDefinition, port: FileDropPortV1, files: readonly File[]): number | undefined {
  if (files[0] !== undefined && takesModelCompanionsV1(app, port, files[0])) {
    const obj = files[0].name.toLowerCase().endsWith(".obj");
    if (files.some(obj ? isObjFileSetCompanionV1 : isModelFileSetCompanionV1)) return Math.min(port.maximumBytes, obj ? MAXIMUM_OBJ_SET_BYTES : MAXIMUM_GLTF_SET_BYTES);
  }
  return port.maximumSetBytes;
}

/** 🧾️ What a drop left out: the document that was taken and the other documents of its set, and the folder files no port accepts. */
export type DroppedSetReportV1 = Readonly<{ opened?: string; documents: number; files: number }>;

const DROPPED_SET_NOTICE_LABELS_V1 = {
  en: { documents: "Of the dropped models only “{file}” is used; skipped: {count}.", files: "Files skipped because their type is not accepted: {count}." },
  de: { documents: "Von den abgelegten Modellen wird nur „{file}“ verwendet; übersprungen: {count}.", files: "Wegen nicht unterstützten Typs übersprungene Dateien: {count}." },
} as const;

/** 🗣️ The one notice of a drop in `locale`; a locale without texts gets every language. Undefined when nothing was left out. */
export function droppedSetNoticeTextV1(report: DroppedSetReportV1, locale: string): string | undefined {
  const texts = localizedTextsV1<"documents" | "files">(DROPPED_SET_NOTICE_LABELS_V1, locale);
  const fill = (kind: "documents" | "files", count: number) => (count === 0 ? [] : [texts[kind].replaceAll("{count}", String(count)).replaceAll("{file}", () => report.opened ?? "")]);
  const lines = [...fill("documents", report.documents), ...fill("files", report.files)];
  return lines.length === 0 ? undefined : lines.join("\n");
}

/** 🥇️ The documents of a set, the one a command takes first: the shallowest path, then the first by name; archive metadata is none. */
function documentsOfSetV1(port: FileDropPortV1, set: readonly File[]): readonly string[] {
  const depth = (name: string) => name.split("/").length;
  return set.filter((file) => !file.name.startsWith("__MACOSX/") && acceptsDroppedFileV1(port.documents ?? [], file)).map((file) => file.name).sort((left, right) => depth(left) - depth(right) || (left < right ? -1 : left > right ? 1 : 0));
}

/** 🛬️ Hands files dropped onto a window to its app's import commands, one after the other, a set at the place of its first file, and the rest to Open File; a set over its byte limit is refused before anything is read. Undefined when the app takes none of them. */
export function importDroppedFilesV1(app: AppDefinition, windowId: string, files: readonly File[], ports: Readonly<{ open: (file: File) => Promise<void>; dispatch: (action: { controllerId: string; action: string; args: Record<string, unknown> }) => Promise<unknown>; refuse: (name: string, maximumBytes: number) => void; report: (report: DroppedSetReportV1) => void }>): Promise<void> | undefined {
  const drops = files.map((file) => ({ file, port: fileDropPortV1(app, file) }));
  if (drops.every(({ port }) => port === undefined)) return undefined;
  const candidates = drops.filter(({ file, port }) => port !== undefined && takesModelCompanionsV1(app, port, file));
  const primary = candidates[0];
  const obj = primary?.file.name.toLowerCase().endsWith(".obj") === true;
  const primaries = candidates.filter(({ file }) => file.name.toLowerCase().endsWith(obj ? ".obj" : ".gltf"));
  const modelSetPort = primary?.port;
  const companions = modelSetPort !== undefined && primaries.every(({ port }) => port?.action === modelSetPort.action)
    ? drops.filter(({ file, port }) => port === undefined && (obj ? isObjFileSetCompanionV1(file) : isModelFileSetCompanionV1(file)))
    : [];
  const claimed = new Set(companions.length === 0 ? [] : [...primaries, ...companions]);
  const hand = (action: string, held: readonly File[]) => ports.dispatch({ controllerId: app.controllerId, action, args: { windowId, [DROPPED_FILE_ARG]: offerPastedMediaV1(held) } });
  return (async () => {
    const handed = new Set<string>();
    let opened: string | undefined;
    let skipped = 0;
    for (const drop of drops) {
      const { file, port } = drop;
      if (claimed.has(drop)) {
        if (drop === primary && port !== undefined) {
          const set = [...claimed].map(member => member.file);
          const maximum = droppedSetMaximumV1(app, port, set) ?? port.maximumBytes;
          if (set.reduce((total, member) => total + member.size, 0) > maximum) ports.refuse(file.name, maximum);
          else await hand(port.action, set);
        }
      } else if (port === undefined) {
        if (!file.name.includes("/")) await ports.open(file);
      } else if (port.maximumSetBytes === undefined) await hand(port.action, [file]);
      else if (!handed.has(port.action)) {
        handed.add(port.action);
        const set = drops.filter((drop) => drop.port?.action === port.action).map((drop) => drop.file);
        if (set.reduce((sum, member) => sum + member.size, 0) > port.maximumSetBytes) ports.refuse(set.map((member) => member.name).join(", "), port.maximumSetBytes);
        else {
          await hand(port.action, set);
          const [first, ...others] = documentsOfSetV1(port, set);
          if (others.length > 0) {
            opened = first;
            skipped += others.length;
          }
        }
      }
    }
    const report = { ...(opened === undefined ? {} : { opened }), documents: skipped, files: handed.size === 0 && claimed.size === 0 ? 0 : drops.filter(drop => !claimed.has(drop) && drop.port === undefined && drop.file.name.includes("/")).length };
    if (report.documents > 0 || report.files > 0) ports.report(report);
  })();
}

/** 📂️ The file-open effect that imports dropped files as if they had been picked together. */
export function droppedFileImportEffectV1(port: FileDropPortV1, files: readonly File[]): Effect {
  return pastedMediaImportEffectV1({ action: port.action, mimeTypes: port.accept, maximumBytes: port.maximumBytes }, files, undefined, port.readAs);
}
