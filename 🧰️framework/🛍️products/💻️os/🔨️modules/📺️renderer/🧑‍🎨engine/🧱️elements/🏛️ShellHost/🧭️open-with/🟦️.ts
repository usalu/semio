/** 🧭️ Which editors can open one picked file, and which of them the person is offered first. */
import type { AppDefinition } from "@semio-tech/framework";
import { naturalFileConvertsV1, naturalFileFormatV1, naturalFileOpenExtensionsV1 } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import type { PickedFileRouteV1 } from "../📂️picked-file-opening/🟦️.ts";

/** 🪟️ One editor of a loaded program. */
export type OpenWithOwnerV1<THandle extends Readonly<{ pluginId: string }>> = Readonly<{ handle: THandle; app: AppDefinition }>;

/** 📂️ File chooser extensions from the format catalogue and loaded editors. */
export function openFileExtensionsV1(extensions: readonly string[], apps: readonly AppDefinition[]): string[] {
  return [...new Set([...extensions, ...apps.flatMap((app) => app.role === "editor" ? [naturalFileFormatV1(app)?.extension ?? "", ...naturalFileOpenExtensionsV1(app)] : []).filter(Boolean)])];
}

/** 🔑️ The identity of one owner among the candidates. */
export function openWithOwnerIdV1(owner: OpenWithOwnerV1<Readonly<{ pluginId: string }>>): string {
  return `${owner.handle.pluginId}\u0000${owner.app.id}`;
}


/** 🪪️ Checks that the original loaded handle and app declaration still own an Open With choice. */
export function openWithOwnerCurrentV1<THandle extends Readonly<{ pluginId: string }>>(
  programs: readonly Readonly<{ handle: THandle; manifest: Readonly<{ apps: readonly AppDefinition[] }> }>[],
  owner: OpenWithOwnerV1<THandle>,
): boolean {
  return programs.some(({ handle, manifest }) => handle === owner.handle && manifest.apps.includes(owner.app));
}

/** 🗂️ The editors that open a file of one of `extensions`, the default first: the editors of another artifact kind whose natural format carries the extension, and `routed`, the owner of the file's own format. An editor that only declares the extension as a further Open extension is offered while it is the hosted editor or no editor owns the format, so opening from any other editor is unchanged. The default is the hosted editor when it is a candidate, else the first converting editor, else `routed`. */
export function openWithCandidatesV1<THandle extends Readonly<{ pluginId: string }>>(input: Readonly<{
  programs: readonly Readonly<{ handle: THandle; manifest: Readonly<{ apps: readonly AppDefinition[] }> }>[];
  extensions: readonly string[];
  routed: OpenWithOwnerV1<THandle> | null;
  host: Readonly<{ pluginId: string; appId: string }> | null;
}>): readonly OpenWithOwnerV1<THandle>[] {
  const converting = input.programs.flatMap(({ handle, manifest }) => manifest.apps.flatMap((app) => {
    const format = app.role === "editor" ? naturalFileFormatV1(app) : null;
    const claims = format !== null && (input.extensions.includes(format.extension.toLowerCase()) || ((input.routed === null || (handle.pluginId === input.host?.pluginId && app.id === input.host.appId)) && naturalFileOpenExtensionsV1(app).some((extension) => input.extensions.includes(extension))));
    return format !== null && claims && naturalFileConvertsV1(app, format) && app.dialect.artifactKind !== input.routed?.app.dialect.artifactKind ? [{ handle, app }] : [];
  }));
  const candidates = input.routed === null ? converting : [...converting, input.routed];
  const hosted = candidates.find((owner) => owner.handle.pluginId === input.host?.pluginId && owner.app.id === input.host.appId);
  return hosted === undefined ? candidates : [hosted, ...candidates.filter((owner) => owner !== hosted)];
}

/** 🧲️ The route of a file whose extension no registered format owns but an editor declares, as the extension of its natural format or as a further Open extension, the hosted editor before any other; `null` when none declares it. */
export function openExtensionRouteV1(input: Readonly<{
  programs: readonly Readonly<{ handle: Readonly<{ pluginId: string }>; manifest: Readonly<{ apps: readonly AppDefinition[] }> }>[];
  fileName: string;
  host: Readonly<{ pluginId: string; appId: string }> | null;
}>): PickedFileRouteV1 | null {
  const extension = /\.[^./\\]*$/u.exec(input.fileName)?.[0].toLowerCase() ?? "";
  const claimants = input.programs.flatMap(({ handle, manifest }) => manifest.apps.filter((app) => app.role === "editor" && app.dialect !== undefined && (naturalFileFormatV1(app)?.extension.toLowerCase() === extension || (naturalFileFormatV1(app) !== null && naturalFileOpenExtensionsV1(app).includes(extension)))).map((app) => ({ handle, app })));
  const claimant = claimants.find((owner) => owner.handle.pluginId === input.host?.pluginId && owner.app.id === input.host.appId) ?? claimants[0];
  if (claimant?.app.dialect === undefined) return null;
  const { artifactKind, standard, subset } = claimant.app.dialect;
  return { kind: "routed", artifactRef: `${artifactKind}@${standard}/${subset}`, resolution: { format: { kindId: artifactKind, shortId: extension.slice(1), aliases: [], mimes: [], extensions: [extension] }, basis: "extension", mimeDisagreesWith: null } };
}
