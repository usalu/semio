import * as React from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, UIDialog } from "@semio-tech/ui-react";
import type { ActionArgDef } from "@semio-tech/framework";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { inspectPickedFilePreviewV1, type PickedFilePreviewProviderV1, type PickedFilePreviewStateV1 } from "../📂️picked-file-opening/🟦️.ts";
import labels from "./🔣️.json" with { type: "json" };
import clipboardSource from "./📋️clipboard-source.json" with { type: "json" };

export type OpenWithOptionV1 = Readonly<{ id: string; label: string }>;
export type OpenWithTextV1 = Readonly<Partial<Record<"title" | "body" | "field" | "submit" | "cancel", string>>>;
export type OpenWithRequestV1 = Readonly<{ name: string; options: readonly OpenWithOptionV1[]; signal: AbortSignal; onChoose?: (option: string) => void; text?: OpenWithTextV1; preview?: Readonly<{ file: Pick<Blob, "slice">; provider: PickedFilePreviewProviderV1; retained?: Readonly<{ bytes: Uint8Array; totalBytes: number }> }> }>;
export type OpenWithViewV1 = Readonly<{ id: number; name: string; options: readonly OpenWithOptionV1[]; text?: OpenWithTextV1; preview?: PickedFilePreviewStateV1 }>;

/** 🧭️ The shell-owned "open with" question of the Open file flow: one open question at a time, settled with the chosen option or `null` (without options and with its own `text` it is a yes-or-no question, settled with `""`); a newer question, the request's own abort or `dispose` settles it with `null`. */
export class OpenWithPromptHostV1 {
  private view: OpenWithViewV1 | null = null;
  private settle: ((option: string | null) => void) | null = null;
  private nextId = 1;
  private previewAbort: AbortController | null = null;
  private readonly listeners = new Set<() => void>();
  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  };
  readonly snapshot = (): OpenWithViewV1 | null => this.view;
  readonly request = ({ name, options, signal, onChoose, text, preview }: OpenWithRequestV1): Promise<string | null> => {
    this.finish(null);
    if (signal.aborted) return Promise.resolve(null);
    const id = this.nextId++;
    return new Promise<string | null>((resolve, reject) => {
      const onAbort = (): void => { if (this.view?.id === id) this.finish(null); };
      this.settle = (option) => {
        signal.removeEventListener("abort", onAbort);
        try {
          if (option !== null && !signal.aborted) onChoose?.(option);
          resolve(option);
        } catch (error) {
          reject(error);
        }
      };
      signal.addEventListener("abort", onAbort, { once: true });
      this.view = { id, name, options, ...(text === undefined ? {} : { text }), ...(preview === undefined ? {} : { preview: { kind: "pending" as const } }) };
      const controller = preview === undefined ? null : new AbortController();
      this.previewAbort = controller;
      this.publish();
      if (preview !== undefined && controller !== null && !controller.signal.aborted) {
        void new Promise<void>((resolve) => setTimeout(resolve, 0)).then(() => inspectPickedFilePreviewV1(preview.file, preview.provider, controller.signal, preview.retained)).then((rows) => {
          if (controller.signal.aborted || this.view?.id !== id) return;
          this.view = { ...this.view, preview: rows?.length ? { kind: "ready", rows } : { kind: "unavailable" } };
          this.publish();
        }).catch(() => {
          if (controller.signal.aborted || this.view?.id !== id) return;
          this.view = { ...this.view, preview: { kind: "unavailable" } };
          this.publish();
        });
      }
    });
  };
  readonly choose = (id: number, option: string): void => { if (this.view?.id === id && (this.view.options.length === 0 ? option === "" : this.view.options.some((entry) => entry.id === option))) this.finish(option); };
  readonly cancel = (id: number): void => { if (this.view?.id === id) this.finish(null); };
  readonly dispose = (): void => this.finish(null);
  private finish(option: string | null): void {
    this.previewAbort?.abort();
    this.previewAbort = null;
    const settle = this.settle;
    const had = this.view !== null;
    this.settle = null;
    this.view = null;
    settle?.(option);
    if (had) this.publish();
  }
  private publish(): void {
    for (const listener of [...this.listeners]) listener();
  }
}

/** 📋️ Chooses the clipboard source without consuming either one; a dismissed or superseded question returns null. */
export async function chooseClipboardSourceV1(host: Pick<OpenWithPromptHostV1, "request">, locale: string, signal: AbortSignal): Promise<"retained" | "system" | null> {
  const text = (part: keyof typeof clipboardSource) => localizedLabelTextV1(clipboardSource[part], locale);
  const choice = await host.request({
    name: "",
    signal,
    options: [{ id: "retained", label: text("retained") }, { id: "system", label: text("system") }],
    text: { title: text("title"), body: text("body"), field: text("field"), submit: text("submit"), cancel: text("cancel") },
  });
  return choice === "retained" || choice === "system" ? choice : null;
}

/** 🗣️ One part of the question in the shell locale; `{file}` is the file name. */
export function openWithTextV1(part: keyof typeof labels, file: string, locale: string): string {
  return localizedLabelTextV1(labels[part], locale).replaceAll("{file}", file);
}

const APP_ARG_V1: ActionArgDef = { id: "app", label: "", schema: { kind: "string", options: [] }, required: true };

/** 🧭️ Accessible modal choice on the framework {@link UIDialog}: a radio group of the editors, the default preselected, Enter opens, Escape and Cancel dismiss. */
export function OpenWithPrompt({ host, locale }: Readonly<{ host: OpenWithPromptHostV1; locale: string }>): React.ReactElement | null {
  const view = React.useSyncExternalStore(host.subscribe, host.snapshot, () => null);
  if (view === null) return null;
  const text = (part: keyof typeof labels): string => (part === "title" || part === "body" || part === "field" || part === "submit" || part === "cancel" ? view.text?.[part] : undefined) ?? openWithTextV1(part, view.name, locale);
  const fallback = view.options[0]?.id ?? "";
  const dialog = {
    id: "openWith",
    title: text("title"),
    body: view.options.length === 0 && view.preview !== undefined ? text("singleBody") : text("body"),
    args: view.options.length === 0 ? [] : [{ ...APP_ARG_V1, label: text("field"), default: fallback }],
    submitAction: "openWith",
    submitLabel: text("submit"),
    cancelLabel: text("cancel"),
  };
  return (
    <UIDialog<ActionArgDef>
      key={view.id}
      dialog={dialog}
      notice={view.preview === undefined ? undefined : (
        <section aria-label={text("previewTitle")} aria-live="polite" tabIndex={0} style={{ minWidth: 0 }} className="focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2">
          {view.preview.kind === "ready" ? (
            <dl style={{ display: "grid", minWidth: 0, gridTemplateColumns: "minmax(0, 2fr) minmax(0, 3fr)", columnGap: "0.75rem", rowGap: "0.25rem" }}>
              {view.preview.rows.map((row) => (
                <React.Fragment key={row.id}>
                  <dt style={{ minWidth: 0, overflowWrap: "anywhere", fontWeight: 500 }}>{localizedLabelTextV1(row.label, locale)}</dt>
                  <dd dir="auto" style={{ minWidth: 0, overflowWrap: "anywhere" }}>{row.value}</dd>
                </React.Fragment>
              ))}
            </dl>
          ) : text(view.preview.kind === "pending" ? "previewPending" : "previewUnavailable")}
        </section>
      )}
      renderField={(def, value, onChange, field) => (
        <SharedBorderRow role="radiogroup" aria-labelledby={field.labelledBy} orientation="vertical" className="w-full">
          {view.options.map((option, index) => (
            <label key={option.id} data-shared-border-cell="" className="flex min-h-6 min-w-0 cursor-pointer items-center px-single py-1 pointer-coarse:min-h-11">
              <input type="radio" name={`${field.id}-${view.id}`} value={option.id} autoFocus={index === 0} checked={(typeof value === "string" ? value : fallback) === option.id} onChange={() => onChange(option.id)} />
              <span className="min-w-0 ps-single [overflow-wrap:anywhere]">{option.label}</span>
            </label>
          ))}
        </SharedBorderRow>
      )}
      onSubmit={(args) => host.choose(view.id, typeof args.app === "string" ? args.app : fallback)}
      onChoose={() => undefined}
      onCancel={() => host.cancel(view.id)}
    />
  );
}
