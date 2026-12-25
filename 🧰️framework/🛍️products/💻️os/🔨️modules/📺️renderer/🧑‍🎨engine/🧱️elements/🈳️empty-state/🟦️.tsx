/** 🈳️ The message and starts a surface with nothing to show draws over itself ({@link ./🧬️schema/🔣️.json}). */
import { SharedBorderRow } from "@semio-tech/ui-react";
import { createContext, useContext, useId, useState } from "../⚛️react-port/🟦️.ts";

export type SurfaceEmptyActionV1 = Readonly<{ action: string; label: string; args?: Readonly<Record<string, unknown>> }>;
export type SurfaceEmptyStateV1 = Readonly<{ message: string; actions: readonly SurfaceEmptyActionV1[] }>;

/** 🗂️ The app's registered examples and how the shell loads one. */
export type SurfaceStartsV1 = Readonly<{ examples: readonly Readonly<{ id: string; label: string }>[]; loadExample: (exampleId: string) => void; openRecent?: Readonly<{ label: string; run: () => void }> }>;

export const SurfaceStartsContextV1 = createContext<SurfaceStartsV1 | undefined>(undefined);

/** 📥️ The empty state a scene states, `null` when it states none or one without a message. */
export function surfaceEmptyStateV1(value: unknown): SurfaceEmptyStateV1 | null {
  const state = value as { readonly message?: unknown; readonly actions?: unknown } | null | undefined;
  if (typeof state?.message !== "string" || state.message === "") return null;
  const actions = (Array.isArray(state.actions) ? (state.actions as readonly SurfaceEmptyActionV1[]) : []).filter((entry) => typeof entry?.action === "string" && typeof entry.label === "string" && entry.action !== "" && entry.label !== "");
  return { message: state.message, actions };
}

const CELL = { type: "button", "data-slot": "shared-border-row-cell", "data-shared-border-cell": "", className: "flex min-h-11 min-w-11 items-center px-3 py-1 text-sm" } as const;

/** 🈳️ The centred, wrapping message with one button per start; keys and presses on it stay off the surface below. */
export function SurfaceEmptyStateOverlayV1({ state, run }: Readonly<{ state: SurfaceEmptyStateV1; run: (action: string, args?: Record<string, unknown>) => void }>) {
  const starts = useContext(SurfaceStartsContextV1);
  const [picking, setPicking] = useState(false);
  const messageId = useId();
  const examples = starts?.examples ?? [];
  const actions = state.actions.filter((entry) => entry.action !== "loadExample" || examples.length > 0);
  const press = (entry: SurfaceEmptyActionV1): void => {
    if (entry.action !== "loadExample") run(entry.action, { ...entry.args });
    else if (examples.length === 1) starts!.loadExample(examples[0]!.id);
    else setPicking((open) => !open);
  };
  const stop = (event: Readonly<{ stopPropagation: () => void }>): void => event.stopPropagation();
  return (
    <div className="pointer-events-none absolute inset-0 z-40 flex items-center justify-center overflow-auto p-4" data-surface-empty-state="">
      <div role="group" aria-labelledby={messageId} className="pointer-events-auto flex max-w-prose flex-col items-center gap-3 text-center" onPointerDown={stop} onDoubleClick={stop} onContextMenu={stop} onKeyDown={(event) => { if (event.key === "Enter" || event.key === " ") event.stopPropagation(); }}>
        <p id={messageId} role="status" className="m-0 break-words text-sm">{state.message}</p>
        {(actions.length > 0 || starts?.openRecent) && (
          <SharedBorderRow overlay="chip" className="max-w-full flex-wrap justify-center select-none">
            {actions.map((entry) => (
              <button key={`${entry.action} ${entry.label}`} {...CELL} data-empty-action={entry.action} aria-expanded={entry.action === "loadExample" && examples.length > 1 ? picking : undefined} onClick={() => press(entry)}>
                {entry.label}
              </button>
            ))}
            {starts?.openRecent && (
              <button {...CELL} data-empty-recent="" onClick={starts.openRecent.run}>
                {starts.openRecent.label}
              </button>
            )}
          </SharedBorderRow>
        )}
        {picking && (
          <SharedBorderRow overlay="chip" className="max-w-full flex-wrap justify-center select-none">
            {examples.map((example) => (
              <button key={example.id} {...CELL} data-empty-example={example.id} onClick={() => starts!.loadExample(example.id)}>
                {example.label}
              </button>
            ))}
          </SharedBorderRow>
        )}
      </div>
    </div>
  );
}
