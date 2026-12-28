/** 📸️ Seeds a shown command form with the document's present values: the program's description names each argument's source in the
 * artifact snapshot (`x-semio-ui.valueSource`), and the snapshot is read once when the form appears, so a later change of the document
 * never overwrites the form and a value the person typed always wins. Until the values are there the form is marked, so that it does not
 * run with declared values nobody chose. */
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { presentActionArgs } from "@semio-tech/framework";

export type PresentValueFormKindV1 = "pane" | "command";
export type PresentValueFormV1 = Readonly<{ kind: PresentValueFormKindV1; key: string; action: string; windowId?: string; serial: number; declaredFor?: string }>;
export type PresentValueSourceV1 = Readonly<{ owner: string; describe: () => Promise<unknown>; read: () => Promise<unknown> }>;
export type PresentValuesStateV1 = "pending" | "unanswered";
export type PresentValueRequestV1 = Readonly<{ serial: number; owner: string; state: PresentValuesStateV1 }>;
export type PresentValueFormsV1 = Readonly<{
  show: (kind: PresentValueFormKindV1, key: string, action: string, windowId?: string) => () => void;
  declare: (request: PresentValueRequestV1) => void;
  subscribe: (listener: () => void) => () => void;
  forms: () => readonly PresentValueFormV1[];
}>;
type StagedV1 = Readonly<Record<string, Readonly<Record<string, unknown>>>>;
type HeldV1 = Readonly<{ sources: Readonly<Record<string, string>>; document: unknown }>;

export const PRESENT_VALUES_PATIENCE_MS_V1 = 3000;
const STATE = "\u0000presentValues";
const registries = new WeakMap<object, PresentValueFormsV1>();

/** 🪪️ A reply applies only to the same opening of the form on the same document. */
export const presentValueRequestV1 = (staged: Readonly<Record<string, unknown>> | undefined) => staged?.[STATE] as PresentValueRequestV1 | undefined;

/** 🚦️ Whether the form holding `staged` still waits for the document's values, or waited in vain. */
export const presentValuesStateV1 = (staged: Readonly<Record<string, unknown>> | undefined): PresentValuesStateV1 | undefined => presentValueRequestV1(staged)?.state;

/** 🗂️ The forms one shell shows, opened by a person or shown on their own. */
export function presentValueFormsV1(owner: object): PresentValueFormsV1 {
  const known = registries.get(owner);
  if (known) return known;
  let serial = 0;
  const shown = new Map<string, PresentValueFormV1 & { readonly count: number }>();
  const listeners = new Set<() => void>();
  let forms: readonly PresentValueFormV1[] = [];
  const publish = (): void => {
    forms = [...shown.values()];
    for (const listener of listeners) listener();
  };
  const registry: PresentValueFormsV1 = {
    show: (kind, key, action, windowId) => {
      const id = JSON.stringify([kind, key]);
      const held = shown.get(id);
      const form = held && held.action === action && held.windowId === windowId ? { ...held, count: held.count + 1 } : { kind, key, action, windowId, serial: ++serial, count: 1 };
      shown.set(id, form);
      if (form.count === 1) publish();
      return () => {
        const current = shown.get(id);
        if (!current || current.serial !== form.serial) return;
        if (current.count > 1) shown.set(id, { ...current, count: current.count - 1 });
        else {
          shown.delete(id);
          publish();
        }
      };
    },
    declare: (request) => {
      if (request.state !== "unanswered") return;
      for (const [id, current] of shown) {
        if (current.serial !== request.serial) continue;
        shown.set(id, { ...current, declaredFor: request.owner });
        publish();
        return;
      }
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    forms: () => forms,
  };
  registries.set(owner, registry);
  return registry;
}

const sourcesOfV1 = (description: unknown, action: string): Readonly<Record<string, string>> =>
  (description as { readonly mutations?: readonly { readonly id: string; readonly valueSources?: Record<string, string> }[] } | null)?.mutations?.find((mutation) => mutation.id === action)?.valueSources ?? {};

/** 🌱️ `staged` with every shown form's present values beneath what the person typed, or its waiting mark. */
export function useSeededStagedArgsV1(kind: PresentValueFormKindV1, staged: StagedV1, registry: PresentValueFormsV1, sourceFor: (form: PresentValueFormV1) => PresentValueSourceV1 | null, patienceMs = PRESENT_VALUES_PATIENCE_MS_V1): StagedV1 {
  const shown = useSyncExternalStore(registry.subscribe, registry.forms, registry.forms);
  const forms = shown.flatMap(form => {
    const source = form.kind === kind ? sourceFor(form) : null;
    return source && form.declaredFor !== source.owner ? [{ form, source, id: JSON.stringify([source.owner, form.serial]) }] : [];
  });
  const [held, setHeld] = useState<ReadonlyMap<string, HeldV1>>(new Map());
  const [late, setLate] = useState<ReadonlySet<string>>(new Set());
  const asked = useRef(new Map<string, ReturnType<typeof setTimeout>>());
  const open = JSON.stringify(forms.map(({ id }) => id));
  useEffect(() => {
    const ids = new Set(forms.map(({ id }) => id));
    for (const [id, timer] of asked.current) {
      if (ids.has(id)) continue;
      clearTimeout(timer);
      asked.current.delete(id);
    }
    setHeld((current) => ([...current.keys()].every((id) => ids.has(id)) ? current : new Map([...current].filter(([id]) => ids.has(id)))));
    setLate((current) => ([...current].every((id) => ids.has(id)) ? current : new Set([...current].filter((id) => ids.has(id)))));
    for (const { id, form, source } of forms) {
      if (asked.current.has(id)) continue;
      const giveUp = (): void => {
        if (asked.current.get(id) === timer) setLate((current) => new Set(current).add(id));
      };
      const timer = setTimeout(giveUp, patienceMs);
      asked.current.set(id, timer);
      void source.describe().then(async (description) => {
        if (asked.current.get(id) !== timer) return;
        const sources = sourcesOfV1(description, form.action);
        const document = Object.keys(sources).length === 0 ? undefined : await source.read();
        if (asked.current.get(id) !== timer) return;
        clearTimeout(timer);
        setHeld((current) => new Map(current).set(id, { sources, document }));
      }).catch((error) => {
        if (asked.current.get(id) !== timer) return;
        clearTimeout(timer);
        giveUp();
        console.warn("[os-shell] the document's present values could not be read", error);
      });
    }
  }, [open]);
  useEffect(() => () => {
    for (const timer of asked.current.values()) clearTimeout(timer);
    asked.current.clear();
  }, []);
  return useMemo(() => {
    const marked = forms.flatMap(({ form, id, source }) => {
      const found = held.get(id), typed = staged[form.key] ?? {};
      if (!found) {
        const request: PresentValueRequestV1 = { serial: form.serial, owner: source.owner, state: late.has(id) ? "unanswered" : "pending" };
        return [[form.key, { ...typed, [STATE]: request }] as const];
      }
      return Object.keys(found.sources).length === 0 ? [] : [[form.key, { ...presentActionArgs(found.sources, found.document, typed), ...typed }] as const];
    });
    return marked.length === 0 ? staged : { ...staged, ...Object.fromEntries(marked) };
  }, [staged, held, late, shown, open]);
}
