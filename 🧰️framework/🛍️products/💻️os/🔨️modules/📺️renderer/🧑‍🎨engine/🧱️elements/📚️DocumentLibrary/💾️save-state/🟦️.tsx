import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import * as React from "../../⚛️react-port/🟦️.ts";
import { saveFailureTextV1 } from "../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { browserStoreTextV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { documentLibraryTextV1 } from "../🟦️.tsx";
import { Icon, SharedBorderRow } from "@semio-tech/ui-react";

export type BrowserSaveStatePropsV1 = Readonly<{
  locale: string;
  unsaved?: boolean;
  /** 🫙️ No library entry holds the document on screen. */
  missing?: boolean;
  failure?: Readonly<{ code: string; message?: string }>;
  viewer?: boolean;
  handover?: "giving" | "lost" | "busy";
  cut?: boolean;
  onOpenCopy?(): void | Promise<void>;
  onTakeOver(): void | Promise<void>;
  onRetry?(): void;
  onSaveFile(): void | Promise<void>;
}>;

/** 🏷️ The one name of what the header says about the document on screen; the header and the leave guard both read it here. */
export function saveStateNameV1(shown: Readonly<{ handover?: string; viewer?: boolean; cut?: boolean; failure?: Readonly<{ code: string }>; missing?: boolean; unsaved?: boolean }>): string {
  return shown.handover ?? (shown.viewer ? "browser-follower" : shown.cut ? "cut" : shown.failure?.code ?? (shown.missing ? "unsaved" : shown.unsaved ? "saving" : "saved"));
}

/** 🚪️ Leaving, reloading and closing ask whenever the header shows anything other than saved; nothing else decides. */
export function leaveAsksV1(state: string | null): boolean {
  return state !== null && state !== "saved";
}

/** ⚖️ What may be said about the document on screen: "saved" only where a library entry holds it and the store confirmed what is shown. `settled` is the shell's own account of unwritten
 * work, asked only where the store has not reported on this document; nothing is ever saved by default. */
export function browserSaveTruthV1(input: Readonly<{ entry: boolean; store: "saved" | "unsaved" | "unknown"; settled: boolean | undefined }>): Readonly<{ missing: boolean; unsaved: boolean }> {
  return { missing: !input.entry, unsaved: !input.entry || (input.store === "unknown" ? input.settled !== false : input.store === "unsaved") };
}

/** 💾️ The save state of the open document, one cell of the top bar: saved, saving, or why not, with a file as the way out. */
export function BrowserSaveStateV1({ locale, missing, unsaved, failure, viewer, cut, handover, onTakeOver, onSaveFile, onOpenCopy, onRetry }: BrowserSaveStatePropsV1): React.ReactElement {
  const [activity, setActivity] = React.useState<"takingOver" | "savingRecoveryFile" | "openingCopy">();
  const flight = React.useRef(false), mounted = React.useRef(true);
  React.useEffect(() => { mounted.current = true; return () => { mounted.current = false; }; }, []);
  const start = (kind: NonNullable<typeof activity>, action: () => void | Promise<void>) => {
    if (flight.current) return;
    flight.current = true;
    setActivity(kind);
    let result: void | Promise<void>;
    try { result = action(); } catch (error) { result = Promise.reject(error); }
    void Promise.resolve(result).catch(error => console.error("[os-shell] document action failed", error)).finally(() => {
      flight.current = false;
      if (mounted.current) setActivity(undefined);
    });
  };
  const stored = (key: Parameters<typeof browserStoreTextV1>[1]) => localizedLabelTextV1({ en: browserStoreTextV1("en", key), de: browserStoreTextV1("de", key) }, locale);
  const text = activity ? documentLibraryTextV1(locale, activity) : handover ? documentLibraryTextV1(locale, handover === "giving" ? "handingOver" : handover) : cut ? documentLibraryTextV1(locale, "cut") : viewer ? stored("follower") : failure ? saveFailureTextV1(failure, locale) : missing ? documentLibraryTextV1(locale, "notYet") : stored(unsaved ? "saving" : "saved");
  const routine = !activity && !handover && !cut && !viewer && !failure;
  return <SharedBorderRow scrollable={{ frameClassName: "h-full shrink" }} role="status" aria-live="polite" aria-busy={activity !== undefined} data-semio-save-state={saveStateNameV1({ handover, viewer, cut, failure, missing, unsaved })} className="h-full whitespace-nowrap text-xs text-muted-foreground [scrollbar-width:none]">
    <span data-shared-border-cell="" className="flex items-center px-single">
      <span className={routine ? "max-w-[32ch] truncate max-sm:sr-only" : "max-w-[32ch] truncate"} title={text}>{text}</span>
      {routine ? <Icon icon={missing || unsaved ? "refresh" : "check"} size="small" className="shrink-0 sm:hidden" aria-hidden /> : null}
    </span>
    {viewer || failure?.code === "browser-follower" ? <button data-shared-border-cell="" type="button" className="px-single underline" disabled={activity !== undefined} onClick={() => start("takingOver", onTakeOver)}>{documentLibraryTextV1(locale, "takeOver")}</button> : null}
    {failure && onRetry ? <button data-shared-border-cell="" type="button" className="px-single underline" disabled={activity !== undefined} onClick={onRetry}>{documentLibraryTextV1(locale, "tryAgain")}</button> : null}
    {failure || handover === "lost" ? <button data-shared-border-cell="" type="button" className="px-single underline" disabled={activity !== undefined && activity !== "savingRecoveryFile"} aria-disabled={activity === "savingRecoveryFile" || undefined} onClick={() => start("savingRecoveryFile", onSaveFile)}>{documentLibraryTextV1(locale, "save")}</button> : null}
    {handover === "lost" && onOpenCopy ? <button data-shared-border-cell="" type="button" className="px-single underline" disabled={activity !== undefined && activity !== "openingCopy"} aria-disabled={activity === "openingCopy" || undefined} onClick={() => start("openingCopy", onOpenCopy)}>{documentLibraryTextV1(locale, "openCopy")}</button> : null}
  </SharedBorderRow>;
}
