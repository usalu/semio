/** 📸️ Seeds a shown command form with the document's present values: the program's description names each argument's source in the
 * artifact snapshot (`x-semio-ui.valueSource`), and the snapshot is read once when the form appears, so a later change of the document
 * never overwrites the form and a value the person typed always wins. Until the values are there the form is marked, so that it does not
 * run with declared values nobody chose. */
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { presentActionArgs } from "@semio-tech/framework";

export type PresentValueFormKindV1 = "pane" | "command";
export type PresentValueFormV1 = Readonly<{ kind: PresentValueFormKindV1; key: string; action: string; declared: boolean }>;
export type PresentValueSourceV1 = Readonly<{ owner: string; describe: () => Promise<unknown>; read: () => Promise<unknown> }>;
export type PresentValuesStateV1 = "pending" | "unanswered";
export type PresentValueFormsV1 = Readonly<{
  show: (kind: PresentValueFormKindV1, key: string, action: string) => () => void;
  declare: (key: string) => void;
  subscribe: (listener: () => void) => () => void;
  forms: () => readonly PresentValueFormV1[];
}>;
type StagedV1 = Readonly<Record<string, Readonly<Record<string, unknown>>>>;
type HeldV1 = Readonly<{ sources: Readonly<Record<string, string>>; document: unknown }>;

export const PRESENT_VALUES_PATIENCE_MS_V1 = 3000;
const STATE = "\u0000presentValues";
const registries = new WeakMap<object, PresentValueFormsV1>();

/** 🚦️ Whether the form holding `staged` still waits for the document's values, or waited in vain. */
export const presentValuesStateV1 = (staged: Readonly<Record<string, unknown>> | undefined): PresentValuesStateV1 | undefined => staged?.[STATE] as PresentValuesStateV1 | undefined;

/** 🗂️ The forms one shell shows, opened by a person or shown on their own. */
export function presentValueFormsV1(owner: object): PresentValueFormsV1 {
  const known = registries.get(owner);
  if (known) return known;
  const shown = new Map<string, PresentValueFormV1 & { readonly count: number }>();
  const listeners = new Set<() => void>();
  let forms: readonly PresentValueFormV1[] = [];
  const publish = (): void => {
    forms = [...shown.values()];
    for (const listener of listeners) listener();
  };
  const registry: PresentValueFormsV1 = {
    show: (kind, key, action) => {
      const held = shown.get(key);
      shown.set(key, { kind, key, action, declared: held?.declared ?? false, count: (held?.count ?? 0) + 1 });
      if (!held) publish();
      return () => {
        const current = shown.get(key)!;
        if (current.count > 1) shown.set(key, { ...current, count: current.count - 1 });
        else {
          shown.delete(key);
          publish();
        }
      };
    },
    declare: (key) => {
      const current = shown.get(key);
      if (!current) return;
      shown.set(key, { ...current, declared: true });
      publish();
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
export function useSeededStagedArgsV1(kind: PresentValueFormKindV1, staged: StagedV1, registry: PresentValueFormsV1, source: PresentValueSourceV1 | null, patienceMs = PRESENT_VALUES_PATIENCE_MS_V1): StagedV1 {
  const shown = useSyncExternalStore(registry.subscribe, registry.forms, registry.forms);
  const forms = source === null ? [] : shown.filter((form) => form.kind === kind);
  const [held, setHeld] = useState<ReadonlyMap<string, HeldV1>>(new Map());
  const [late, setLate] = useState<ReadonlySet<string>>(new Set());
  const asked = useRef(new Map<string, ReturnType<typeof setTimeout>>());
  const idOf = (form: PresentValueFormV1): string => `${source?.owner}\n${form.key}`;
  const open = forms.map(idOf).join("\n\n");
  useEffect(() => {
    const ids = new Set(forms.map(idOf));
    for (const [id, timer] of asked.current) {
      if (ids.has(id)) continue;
      clearTimeout(timer);
      asked.current.delete(id);
    }
    setHeld((current) => ([...current.keys()].every((id) => ids.has(id)) ? current : new Map([...current].filter(([id]) => ids.has(id)))));
    setLate((current) => ([...current].every((id) => ids.has(id)) ? current : new Set([...current].filter((id) => ids.has(id)))));
    for (const form of forms) {
      const id = idOf(form);
      if (asked.current.has(id)) continue;
      const giveUp = (): void => setLate((current) => new Set(current).add(id));
      const timer = setTimeout(giveUp, patienceMs);
      asked.current.set(id, timer);
      void source!.describe().then(async (description) => {
        const sources = sourcesOfV1(description, form.action);
        const document = Object.keys(sources).length === 0 ? undefined : await source!.read();
        if (asked.current.get(id) !== timer) return;
        clearTimeout(timer);
        setHeld((current) => new Map(current).set(id, { sources, document }));
      }).catch((error) => {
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
    const marked = forms.flatMap((form) => {
      if (form.declared) return [];
      const id = idOf(form), found = held.get(id), typed = staged[form.key] ?? {};
      if (!found) return [[form.key, { ...typed, [STATE]: late.has(id) ? "unanswered" : "pending" }] as const];
      return Object.keys(found.sources).length === 0 ? [] : [[form.key, { ...presentActionArgs(found.sources, found.document, typed), ...typed }] as const];
    });
    return marked.length === 0 ? staged : { ...staged, ...Object.fromEntries(marked) };
  }, [staged, held, late, shown, open]);
}
