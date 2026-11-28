import * as React from "../../⚛️react-port/🟦️.ts";
import { Input, UIDialog } from "@semio-tech/ui-react";
import type { ActionArgDef } from "@semio-tech/framework";
import { openSecretPromptTextV1, type OpenSecretRequestV1 } from "../../🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";

export type OpenSecretPromptViewV1 = Readonly<{ id: number; name: string; attempt: number }>;

/** 🔑️ The shell-owned password prompt of the Open file flow: one open prompt at a time, settled with the typed secret or `null`; a newer request, the request's own abort or `dispose` settles it with `null`. */
export class OpenSecretPromptHostV1 {
  private view: OpenSecretPromptViewV1 | null = null;
  private settle: ((secret: string | null) => void) | null = null;
  private nextId = 1;
  private readonly listeners = new Set<() => void>();
  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  };
  readonly snapshot = (): OpenSecretPromptViewV1 | null => this.view;
  readonly request = ({ name, attempt, signal }: OpenSecretRequestV1): Promise<string | null> => {
    this.finish(null);
    if (signal.aborted) return Promise.resolve(null);
    const id = this.nextId++;
    return new Promise<string | null>((resolve) => {
      const onAbort = (): void => { if (this.view?.id === id) this.finish(null); };
      this.settle = (secret) => {
        signal.removeEventListener("abort", onAbort);
        resolve(secret);
      };
      signal.addEventListener("abort", onAbort, { once: true });
      this.view = { id, name, attempt };
      this.publish();
    });
  };
  readonly submit = (id: number, secret: string): void => { if (this.view?.id === id) this.finish(secret); };
  readonly cancel = (id: number): void => { if (this.view?.id === id) this.finish(null); };
  readonly dispose = (): void => this.finish(null);
  private finish(secret: string | null): void {
    const settle = this.settle;
    const had = this.view !== null;
    this.settle = null;
    this.view = null;
    settle?.(secret);
    if (had) this.publish();
  }
  private publish(): void {
    for (const listener of [...this.listeners]) listener();
  }
}

const SECRET_ARG_V1: ActionArgDef = { id: "secret", label: "", schema: { kind: "string", options: [] }, required: true };

/** 🔑️ Accessible modal password dialog on the framework {@link UIDialog}: titled, described by the file name, a labelled `type=password` field, Enter submits, Escape and Cancel dismiss; a refused retry adds a `role=alert` message the field is described by. */
export function OpenSecretPrompt({ host, locale }: Readonly<{ host: OpenSecretPromptHostV1; locale: string }>): React.ReactElement | null {
  const view = React.useSyncExternalStore(host.subscribe, host.snapshot, () => null);
  const alertId = React.useId();
  if (view === null) return null;
  const wrong = view.attempt > 0;
  const text = (part: Parameters<typeof openSecretPromptTextV1>[0]): string => openSecretPromptTextV1(part, view.name, locale);
  const dialog = {
    id: "openSecret",
    title: text("title"),
    body: text("body"),
    args: [{ ...SECRET_ARG_V1, label: text("field") }],
    submitAction: "openSecret",
    submitLabel: text("submit"),
    cancelLabel: text("cancel"),
  };
  return (
    <UIDialog<ActionArgDef>
      key={view.id}
      dialog={dialog}
      notice={wrong ? <p id={alertId} role="alert" className="text-xs text-destructive-foreground">{text("wrong")}</p> : undefined}
      renderField={(def, value, onChange, field) => (
        <Input
          id={`${field.id}-${view.id}`}
          name="secret"
          type="password"
          autoComplete="off"
          autoFocus
          required={field.required}
          aria-labelledby={field.labelledBy}
          aria-describedby={wrong ? alertId : undefined}
          aria-invalid={wrong ? true : undefined}
          className="h-medium w-full min-w-0"
          value={typeof value === "string" ? value : ""}
          onChange={(event) => onChange(event.target.value)}
        />
      )}
      onSubmit={(args) => host.submit(view.id, typeof args.secret === "string" ? args.secret : "")}
      onChoose={() => undefined}
      onCancel={() => host.cancel(view.id)}
    />
  );
}
