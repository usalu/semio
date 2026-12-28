import * as React from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, UIDialog } from "@semio-tech/ui-react";
import type { ActionArgDef } from "@semio-tech/framework";
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import labels from "./🔣️.json" with { type: "json" };

export type OpenWithOptionV1 = Readonly<{ id: string; label: string }>;
export type OpenWithTextV1 = Readonly<Partial<Record<"title" | "body" | "submit" | "cancel", string>>>;
export type OpenWithRequestV1 = Readonly<{ name: string; options: readonly OpenWithOptionV1[]; signal: AbortSignal; text?: OpenWithTextV1 }>;
export type OpenWithViewV1 = Readonly<{ id: number; name: string; options: readonly OpenWithOptionV1[]; text?: OpenWithTextV1 }>;

/** 🧭️ The shell-owned "open with" question of the Open file flow: one open question at a time, settled with the chosen option or `null` (without options and with its own `text` it is a yes-or-no question, settled with `""`); a newer question, the request's own abort or `dispose` settles it with `null`. */
export class OpenWithPromptHostV1 {
  private view: OpenWithViewV1 | null = null;
  private settle: ((option: string | null) => void) | null = null;
  private nextId = 1;
  private readonly listeners = new Set<() => void>();
  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  };
  readonly snapshot = (): OpenWithViewV1 | null => this.view;
  readonly request = ({ name, options, signal, text }: OpenWithRequestV1): Promise<string | null> => {
    this.finish(null);
    if (signal.aborted) return Promise.resolve(null);
    const id = this.nextId++;
    return new Promise<string | null>((resolve) => {
      const onAbort = (): void => { if (this.view?.id === id) this.finish(null); };
      this.settle = (option) => {
        signal.removeEventListener("abort", onAbort);
        resolve(option);
      };
      signal.addEventListener("abort", onAbort, { once: true });
      this.view = { id, name, options, ...(text === undefined ? {} : { text }) };
      this.publish();
    });
  };
  readonly choose = (id: number, option: string): void => { if (this.view?.id === id && (this.view.options.length === 0 ? option === "" : this.view.options.some((entry) => entry.id === option))) this.finish(option); };
  readonly cancel = (id: number): void => { if (this.view?.id === id) this.finish(null); };
  readonly dispose = (): void => this.finish(null);
  private finish(option: string | null): void {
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

/** 🗣️ One part of the question in the shell locale; `{file}` is the file name. */
export function openWithTextV1(part: keyof typeof labels, file: string, locale: string): string {
  return localizedLabelTextV1(labels[part], locale).replaceAll("{file}", file);
}

const APP_ARG_V1: ActionArgDef = { id: "app", label: "", schema: { kind: "string", options: [] }, required: true };

/** 🧭️ Accessible modal choice on the framework {@link UIDialog}: a radio group of the editors, the default preselected, Enter opens, Escape and Cancel dismiss. */
export function OpenWithPrompt({ host, locale }: Readonly<{ host: OpenWithPromptHostV1; locale: string }>): React.ReactElement | null {
  const view = React.useSyncExternalStore(host.subscribe, host.snapshot, () => null);
  if (view === null) return null;
  const text = (part: keyof typeof labels): string => (part === "field" ? undefined : view.text?.[part]) ?? openWithTextV1(part, view.name, locale);
  const fallback = view.options[0]?.id ?? "";
  const dialog = {
    id: "openWith",
    title: text("title"),
    body: text("body"),
    args: view.options.length === 0 ? [] : [{ ...APP_ARG_V1, label: text("field"), default: fallback }],
    submitAction: "openWith",
    submitLabel: text("submit"),
    cancelLabel: text("cancel"),
  };
  return (
    <UIDialog<ActionArgDef>
      key={view.id}
      dialog={dialog}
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
