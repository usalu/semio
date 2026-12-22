/** 🧭️ Which editors can open one picked file, and which of them the person is offered first. */
import type { AppDefinition } from "@semio-tech/framework";
import { naturalFileConvertsV1, naturalFileFormatV1 } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";

/** 🪟️ One editor of a loaded program. */
export type OpenWithOwnerV1<THandle extends Readonly<{ pluginId: string }>> = Readonly<{ handle: THandle; app: AppDefinition }>;

/** 🔑️ The identity of one owner among the candidates. */
export function openWithOwnerIdV1(owner: OpenWithOwnerV1<Readonly<{ pluginId: string }>>): string {
  return `${owner.handle.pluginId}\u0000${owner.app.id}`;
}

/** 🗂️ The editors that open a file of one of `extensions`, the default first: the editors of another artifact kind whose natural format carries the extension, and `routed`, the owner of the file's own format. The default is the hosted editor when it is a candidate, else the first converting editor, else `routed`. */
export function openWithCandidatesV1<THandle extends Readonly<{ pluginId: string }>>(input: Readonly<{
  programs: readonly Readonly<{ handle: THandle; manifest: Readonly<{ apps: readonly AppDefinition[] }> }>[];
  extensions: readonly string[];
  routed: OpenWithOwnerV1<THandle> | null;
  host: Readonly<{ pluginId: string; appId: string }> | null;
}>): readonly OpenWithOwnerV1<THandle>[] {
  const converting = input.programs.flatMap(({ handle, manifest }) => manifest.apps.flatMap((app) => {
    const format = app.role === "editor" ? naturalFileFormatV1(app) : null;
    return format !== null && input.extensions.includes(format.extension.toLowerCase()) && naturalFileConvertsV1(app, format) && app.dialect.artifactKind !== input.routed?.app.dialect.artifactKind ? [{ handle, app }] : [];
  }));
  const candidates = input.routed === null ? converting : [...converting, input.routed];
  const hosted = candidates.find((owner) => owner.handle.pluginId === input.host?.pluginId && owner.app.id === input.host.appId);
  return hosted === undefined ? candidates : [hosted, ...candidates.filter((owner) => owner !== hosted)];
}
