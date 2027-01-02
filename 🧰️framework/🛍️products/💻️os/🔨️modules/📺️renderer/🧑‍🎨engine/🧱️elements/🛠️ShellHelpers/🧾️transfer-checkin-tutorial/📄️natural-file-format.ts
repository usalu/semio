import { OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID, type ActionDefinition, type AppDefinition } from "@semio-tech/framework";

/** 📄️ Exact natural representation mounted by one editor definition. */
export type NaturalFileFormatV1 = Readonly<{ formatKind: string; extension: string; mediaType: string; binary: boolean }>;

const naturalFileVerbs = (app: AppDefinition): readonly Readonly<{ id: string; args?: ActionDefinition["args"] }>[] =>
  [...(app.actions ?? []), ...app.windowKinds.flatMap(kind => kind.actions ?? []), ...(app.commands ?? []), ...(app.modes ?? []).flatMap(mode => mode.commands ?? [])];

/** 🗃️ The further file extensions an editor's Open File declares beside its natural format's own, in lower case: the hidden argument `openExtensions`, comma separated. Empty for an editor without one. */
export function naturalFileOpenExtensionsV1(app: AppDefinition): readonly string[] {
  const verbs = naturalFileVerbs(app);
  const declared = verbs.filter((candidate) => candidate.id === OPEN_ARTIFACT_FILE_ACTION_ID).flatMap((candidate) => candidate.args ?? []).find((argument) => argument.id === "openExtensions")?.default;
  return typeof declared === "string" ? declared.split(",").map((extension) => extension.trim().toLowerCase()).filter((extension) => /^\.[a-z0-9]+$/u.test(extension)) : [];
}

/** 📄️ Reads a native codec only from the paired Open/Save declaration — an action of the app or a window kind, or an app or mode command, whichever the program declares — and matching App I/O lists. A window that opens files of its own, such as a weather file, repeats the action without a format and is passed over. */
export function naturalFileFormatV1(app: AppDefinition): NaturalFileFormatV1 | null {
  const verbs = naturalFileVerbs(app);
  const declaring = (actionId: string) => verbs.find((candidate) => candidate.id === actionId && candidate.args?.some((argument) => argument.id === "formatKind"));
  const [save, open] = [declaring(SAVE_ARTIFACT_FILE_ACTION_ID), declaring(OPEN_ARTIFACT_FILE_ACTION_ID)];
  if (save === undefined || open === undefined) return null;
  const read = (action: Readonly<{ args?: ActionDefinition["args"] }>): NaturalFileFormatV1 | null => {
    const defaults = new Map((action.args ?? []).map((argument) => [argument.id, argument.default]));
    const formatKind = defaults.get("formatKind");
    const extension = defaults.get("extension");
    const mediaType = defaults.get("mediaType");
    const binary = defaults.get("binary");
    return typeof formatKind === "string" && typeof extension === "string" && /^\.[A-Za-z0-9]+$/u.test(extension) && typeof mediaType === "string" && typeof binary === "boolean"
      ? { formatKind, extension, mediaType, binary }
      : null;
  };
  const saveFormat = read(save);
  const openFormat = read(open);
  if (
    saveFormat === null ||
    openFormat === null ||
    saveFormat.formatKind !== openFormat.formatKind ||
    saveFormat.extension !== openFormat.extension ||
    saveFormat.mediaType !== openFormat.mediaType ||
    saveFormat.binary !== openFormat.binary
  )
    return null;
  if (!app.io.exportFormats.includes(saveFormat.formatKind) || !app.io.importFormats.includes(saveFormat.formatKind)) return null;
  return saveFormat;
}

/** 🔊️ Checks that an editor can import this exact generated binary representation. */
export function matchesGeneratedMediaImportV1(app: AppDefinition, generated: Readonly<{ formatKind: string; mediaType: string }>): boolean {
  const format = naturalFileFormatV1(app);
  return app.role === "editor" && format?.binary === true && format.formatKind === generated.formatKind && format.mediaType === generated.mediaType;
}

/** 📥️ Selects the first admitted source transport before a native editor is created. */
export function naturalFileIntakeV1(
  format: Pick<NaturalFileFormatV1, "binary">,
  extent: number,
  limits: Readonly<{ maximumInline: number; maximumPaged: number }>,
): "media" | "paged" | "too-large" {
  if (extent <= limits.maximumInline) return "media";
  return format.binary && extent <= limits.maximumPaged ? "paged" : "too-large";
}
