/** 🧭️ Which chrome a shell shows by how it is composed: a host of many apps, or a shell pinned to one app with or without a
 * hub. The profiles are configuration (`./🔣️.json`); a region a profile hides stays part of the framework.
 *
 * 🧫️ Laws: `./🧫️fixtures/🔣️.json`. */
import configuration from "./🔣️.json" with { type: "json" };
import labels from "./🗣️labels/🔣️.json" with { type: "json" };

export type ChromeRegionRuleV1 = "always" | "never" | "active" | "expanded";
export type ChromeRegionV1 = "presence" | "hubConnection" | "remoteSync" | "chat" | "taskManager" | "windowActionsChip" | "emptyUtilityChip" | "floatingContextMenu";
export type ChromeProfileNameV1 = "hosted" | "pinned" | "pinnedLocal";
export type ChromeProfileV1 = Readonly<Record<ChromeRegionV1, ChromeRegionRuleV1> & { documentBar: boolean }>;
export type DocumentActionV1 = Readonly<{ id: string; verb: "new" | "open" | "save"; icon: string; keys: string }>;
export type PinnedChromeLabelV1 = keyof typeof labels;

export const DOCUMENT_ACTIONS_V1 = configuration.documentActions as readonly DocumentActionV1[];

/** 🗂️ The name of the profile of a shell. */
export function chromeProfileNameV1(hostMode: boolean, hubConfigured: boolean): ChromeProfileNameV1 {
  return hostMode ? "hosted" : hubConfigured ? "pinned" : "pinnedLocal";
}

/** 🗂️ The chrome profile of a shell. */
export function chromeProfileV1(hostMode: boolean, hubConfigured: boolean): ChromeProfileV1 {
  return configuration.profiles[chromeProfileNameV1(hostMode, hubConfigured)] as ChromeProfileV1;
}

/** 👁️ Whether a region is shown; `active` says that it has something to show or is open. */
export function chromeRegionShownV1(rule: ChromeRegionRuleV1, active: boolean): boolean {
  return rule === "always" || (rule !== "never" && active);
}

/** 🫙️ Whether the shell still shows the blank document a program starts with: nothing was put into it (an example, a stored,
 * imported or new document) and nothing was ever opened or edited for this app. */
export function untouchedDocumentV1(sight: Readonly<{ shown: boolean; openedName: string; used: boolean; uncommittedEdits: number; canUndo: boolean }>): boolean {
  return !sight.shown && sight.openedName === "" && !sight.used && sight.uncommittedEdits === 0 && !sight.canUndo;
}

const shown = new Set<string>();

/** 📄️ A program instance is being given a document; said before it arrives, so nothing invites to open one over it. */
export function noteDocumentShownV1(program: Readonly<{ pluginId: string; instanceId: number }>): void {
  shown.add(`${program.pluginId}:${program.instanceId}`);
  publish();
}

export const documentShownV1 = (documentKey: string): boolean => shown.has(documentKey);

/** ✏️ The applied edits after the history position `savedSeq` the document was last saved to a file at. */
export function unsavedEditsV1(entries: Readonly<Record<string, Readonly<{ seq: number; kind: string; applied?: boolean }>>>, savedSeq: number): number {
  return Object.values(entries).filter((entry) => entry.seq > savedSeq && entry.kind === "mutation" && entry.applied !== false).length;
}

/** 🔖️ Where this device remembers that the reader has worked in an app. */
export function documentUseKeyV1(pluginId: string, appId: string): string {
  return `semio.shell.documentUsed:${pluginId}:${appId}`;
}

let saves = 0;
let pending: Readonly<{ replacement: DocumentReplacementV1; settle: (agreed: boolean) => void }> | null = null;
const listeners = new Set<() => void>();
const publish = (): void => { for (const listener of [...listeners]) listener(); };

/** 📣️ Tells `listener` of a file save or a request to replace the open document. */
export function subscribeDocumentSessionV1(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

export function noteDocumentSavedV1(): void {
  saves += 1;
  publish();
}

export function documentSavesV1(): number {
  return saves;
}

/** 🔁️ What is about to take the open document's place: a blank one, or the file `name`. */
export type DocumentReplacementV1 = Readonly<{ kind: "new" }> | Readonly<{ kind: "open"; name: string }>;

/** 🔁️ Asks to replace the open document; resolves `true` at once when nothing would be lost, else with the reader's answer.
 * A newer request declines the one still waiting. Ask only in a shell whose chrome mounts the question (`documentBar`). */
export function requestDocumentReplacementV1(replacement: DocumentReplacementV1): Promise<boolean> {
  return new Promise((settle) => {
    const superseded = pending;
    pending = { replacement, settle };
    superseded?.settle(false);
    publish();
  });
}

export function pendingDocumentReplacementV1(): DocumentReplacementV1 | null {
  return pending?.replacement ?? null;
}

export function answerDocumentReplacementV1(agreed: boolean): void {
  const answered = pending;
  if (answered === null) return;
  pending = null;
  answered.settle(agreed);
  publish();
}

const NAME_TAIL_GRAPHEMES = 8;

/** ✂️ A file name split for shortening in the middle: the head gives way, the tail (end of the name and extension) stays. */
export function middleSplitNameV1(name: string): Readonly<{ head: string; tail: string }> {
  const graphemes = Array.from(new Intl.Segmenter().segment(name), (part) => part.segment);
  if (graphemes.length <= NAME_TAIL_GRAPHEMES * 2) return { head: name, tail: "" };
  return { head: graphemes.slice(0, -NAME_TAIL_GRAPHEMES).join(""), tail: graphemes.slice(-NAME_TAIL_GRAPHEMES).join("") };
}

/** 🗣️ The question and the confirming choice for one replacement in the reader's language. */
export function documentReplacementTextV1(replacement: DocumentReplacementV1, locale: string): Readonly<{ body: string; proceed: string }> {
  return replacement.kind === "new"
    ? { body: pinnedChromeLabelV1("newBody", locale), proceed: pinnedChromeLabelV1("newProceed", locale) }
    : { body: pinnedChromeLabelV1("openBody", locale).replace("{name}", () => replacement.name), proceed: pinnedChromeLabelV1("openProceed", locale) };
}

/** 🌐️ One label of the pinned chrome in the reader's language. */
export function pinnedChromeLabelV1(label: PinnedChromeLabelV1, locale: string): string {
  return labels[label][locale === "de" ? "de" : "en"];
}

/** 🫙️ The invitation of the empty state, naming the file kind the app declares. */
export function emptyDocumentTextV1(extension: string | null, locale: string): string {
  return extension === null
    ? pinnedChromeLabelV1("emptyWithoutKind", locale)
    : pinnedChromeLabelV1("emptyWithKind", locale).replace("{kind}", extension.slice(1).toUpperCase());
}
