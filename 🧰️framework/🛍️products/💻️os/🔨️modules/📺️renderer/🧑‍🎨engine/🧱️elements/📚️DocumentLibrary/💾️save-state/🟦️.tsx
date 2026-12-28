import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import * as React from "../../⚛️react-port/🟦️.ts";
import { saveFailureTextV1 } from "../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { browserStoreTextV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { documentLibraryTextV1 } from "../🟦️.tsx";

export type BrowserSaveStatePropsV1 = Readonly<{
  locale: string;
  unsaved?: boolean;
  failure?: Readonly<{ code: string; message?: string }>;
  viewer?: boolean;
  handover?: "giving" | "lost" | "busy";
  cut?: boolean;
  onOpenCopy?(): void;
  onTakeOver(): void;
  onSaveFile(): void;
}>;

/** 💾️ The save state of the open document, one cell of the top bar: saved, saving, or why not, with a file as the way out. */
export function BrowserSaveStateV1({ locale, unsaved, failure, viewer, cut, handover, onTakeOver, onSaveFile, onOpenCopy }: BrowserSaveStatePropsV1): React.ReactElement {
  const stored = (key: Parameters<typeof browserStoreTextV1>[1]) => localizedLabelTextV1({ en: browserStoreTextV1("en", key), de: browserStoreTextV1("de", key) }, locale);
  const text = handover ? documentLibraryTextV1(locale, handover === "giving" ? "handingOver" : handover) : cut ? documentLibraryTextV1(locale, "cut") : viewer ? stored("follower") : failure ? saveFailureTextV1(failure, locale) : stored(unsaved ? "saving" : "saved");
  return <div role="status" aria-live="polite" data-semio-save-state={handover ?? (viewer ? "browser-follower" : failure?.code ?? (unsaved ? "saving" : "saved"))} className="flex h-full min-w-0 items-center gap-single px-single text-xs text-muted-foreground">
    <span className="max-w-[32ch] truncate" title={text}>{text}</span>
    {viewer || failure?.code === "browser-follower" ? <button type="button" className="shrink-0 px-single underline" onClick={onTakeOver}>{documentLibraryTextV1(locale, "takeOver")}</button> : null}
    {failure || handover === "lost" ? <button type="button" className="shrink-0 px-single underline" onClick={onSaveFile}>{documentLibraryTextV1(locale, "save")}</button> : null}
    {handover === "lost" ? <button type="button" className="shrink-0 px-single underline" onClick={onOpenCopy}>{documentLibraryTextV1(locale, "openCopy")}</button> : null}
  </div>;
}
