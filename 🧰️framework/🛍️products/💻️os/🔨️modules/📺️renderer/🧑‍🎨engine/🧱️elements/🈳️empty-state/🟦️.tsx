/** 🈳️ The message and starts a surface with nothing to show draws over itself ({@link ./🧬️schema/🔣️.json}). */
import { cn, registerEscapeKeeperV1, SharedBorderPrompt, SharedBorderRow } from "@semio-tech/ui-react";
import { createContext, useContext, useEffect, useId, useLayoutEffect, useRef, useState } from "../⚛️react-port/🟦️.ts";

export type SurfaceEmptyActionV1 = Readonly<{ action: string; label: string; args?: Readonly<Record<string, unknown>> }>;
export type SurfaceEmptyStateV1 = Readonly<{ message: string; actions: readonly SurfaceEmptyActionV1[] }>;

/** 🗂️ The app's registered examples and how the shell loads one. */
export type SurfaceStartsV1 = Readonly<{ examples: readonly Readonly<{ id: string; label: string }>[]; loadExample: (exampleId: string) => void; openRecent?: Readonly<{ label: string; run: () => void }> }>;

export const SurfaceStartsContextV1 = createContext<SurfaceStartsV1 | undefined>(undefined);

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function surfaceAction(value: unknown): value is SurfaceEmptyActionV1 {
  return record(value) && typeof value.action === "string" && value.action.length > 0
    && typeof value.label === "string" && value.label.length > 0
    && (value.args === undefined || record(value.args))
    && Object.keys(value).every(key => key === "action" || key === "label" || key === "args");
}

/** 📥️ Decode the complete surface contract before exposing any of its actions. */
export function surfaceEmptyStateV1(value: unknown): SurfaceEmptyStateV1 | null {
  if (!record(value) || typeof value.message !== "string" || !value.message.length) return null;
  if (Object.keys(value).some(key => key !== "message" && key !== "actions")) return null;
  const actions = value.actions === undefined ? [] : value.actions;
  if (!Array.isArray(actions) || !actions.every(surfaceAction)) return null;
  return { message: value.message, actions };
}

/** 📍️ Where the starts stand: centred at the lower edge of the free area, under the window's tabs and above its tools. */
const PLACE = "pointer-events-none absolute inset-0 z-40 flex flex-col items-center justify-end px-2 pt-16 pb-10";
/** 🪧️ The one opaque box they stand in, so they read on every drawing; only its buttons take the pointer, and it scrolls where the window is too low. */
const BOX = "pointer-events-none flex max-h-full min-h-0 max-w-full flex-col overflow-y-auto bg-background text-foreground [&_button]:pointer-events-auto";

const CELL = { type: "button", "data-slot": "shared-border-row-cell", "data-shared-border-cell": "", className: "flex min-h-11 min-w-11 max-w-full flex-auto items-center justify-center px-3 py-1 text-sm leading-5 [overflow-wrap:anywhere]" } as const;

/** 🈳️ One set of localized starts for canvas, world and graph surfaces. */
export function SurfaceEmptyStateOverlayV1({ state, run, className, ...attributes }: Readonly<{ state: SurfaceEmptyStateV1; run: (action: string, args?: Record<string, unknown>) => void; className?: string }>) {
  const starts = useContext(SurfaceStartsContextV1);
  const [picking, setPicking] = useState(false);
  const overlay = useRef<HTMLDivElement>(null);
  const toggle = useRef<HTMLButtonElement>(null);
  const pickerId = useId();
  const examples = starts?.examples ?? [];
  const actions = state.actions.filter(entry => entry.action !== "loadExample" || examples.length > 0);
  const expanded = picking && examples.length > 1 && actions.some(entry => entry.action === "loadExample");
  useEffect(() => {
    if (!expanded) {
      if (picking) setPicking(false);
      return;
    }
    return registerEscapeKeeperV1(event => event.target instanceof Node && !!overlay.current?.contains(event.target));
  }, [expanded, picking]);
  useLayoutEffect(() => {
    const element = overlay.current;
    return () => {
      if (element?.contains(element.ownerDocument.activeElement)) element.parentElement?.closest<HTMLElement>("[tabindex]")?.focus({ preventScroll: true });
    };
  }, []);
  const collapse = () => {
    setPicking(false);
    toggle.current?.focus();
  };
  const press = (entry: SurfaceEmptyActionV1): void => {
    if (entry.action !== "loadExample") run(entry.action, { ...entry.args });
    else if (examples.length === 1) starts!.loadExample(examples[0]!.id);
    else setPicking(open => !open);
  };
  return (
    <div {...attributes} ref={overlay} className={cn(PLACE, className)} data-surface-empty-state=""
      onKeyDown={event => {
        if (event.key !== "Escape" || !expanded || event.nativeEvent.isComposing || event.defaultPrevented) return;
        event.preventDefault();
        event.stopPropagation();
        collapse();
      }}>
      <div className={BOX} data-surface-empty-box=""><SharedBorderPrompt message={state.message}>
        {(actions.length > 0 || starts?.openRecent) && (
          <SharedBorderRow wrap framed={false} data-shared-border-cell="" className="select-none">
            {actions.map(entry => {
              const picker = entry.action === "loadExample" && examples.length > 1;
              return <button key={`${entry.action} ${entry.label}`} {...CELL} data-empty-action={entry.action} ref={picker ? toggle : undefined}
                aria-expanded={picker ? expanded : undefined} aria-controls={picker && expanded ? pickerId : undefined} onClick={() => press(entry)}>
                {entry.label}
              </button>;
            })}
            {starts?.openRecent && <button {...CELL} data-empty-recent="" onClick={starts.openRecent.run}>{starts.openRecent.label}</button>}
          </SharedBorderRow>
        )}
        {expanded && (
          <SharedBorderRow id={pickerId} wrap framed={false} data-shared-border-cell="" className="select-none">
            {examples.map(example => (
              <button key={example.id} {...CELL} data-empty-example={example.id} onClick={() => { collapse(); starts!.loadExample(example.id); }}>
                {example.label}
              </button>
            ))}
          </SharedBorderRow>
        )}
      </SharedBorderPrompt></div>
    </div>
  );
}
