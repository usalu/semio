/** 🔢️ Typing a value by label or key, and the one marked value a bare number sets. Twin of the Rust `⌨️typed`; shared fixture `⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🔢️typed-values`. */

import { type InteractionSpec, interactionDefinitions } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { evalExpr } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import { interactionLengthEntryForState, interactionScalarEntryForState, listKeyedInteractionTransitions, mergeInteractionSpatial, offeredEntryRows } from "../../../🎬️actions/🎰️interaction-state/🟦️.ts";

/** 🏷️ The names of the values the tools take, by context field or `set.` event suffix. */
const VALUE_NAMES: Readonly<Record<string, readonly [string, string]>> = {
  angle: ["Angle", "Winkel"],
  breadth: ["Breadth", "Raumtiefe"],
  capital: ["Capital", "Kapitell"],
  clear: ["Clear height", "Lichte Höhe"],
  count: ["Count", "Anzahl"],
  depth: ["Depth", "Tiefe"],
  diameter: ["Diameter", "Durchmesser"],
  distance: ["Distance", "Abstand"],
  divisions: ["Divisions", "Unterteilungen"],
  eave: ["Eave height", "Traufhöhe"],
  elevation: ["Elevation", "Höhenlage"],
  factor: ["Factor", "Faktor"],
  floorDepth: ["Floor build-up above", "Deckenaufbau darüber"],
  footprint: ["Footprint", "Grundfläche"],
  going: ["Going", "Auftritt"],
  gvalue: ["g-value", "g-Wert"],
  height: ["Height", "Höhe"],
  insulation: ["Insulation", "Dämmung"],
  length: ["Length", "Länge"],
  level: ["Level", "Ebene"],
  offset: ["Offset", "Versatz"],
  overhang: ["Overhang", "Überstand"],
  pitch: ["Pitch", "Neigung"],
  pressure: ["Soil pressure", "Bodenpressung"],
  projection: ["Projection", "Auskragung"],
  radius: ["Radius", "Radius"],
  ratio: ["Ratio", "Verhältnis"],
  rise: ["Rise", "Steigung"],
  sill: ["Sill height", "Brüstungshöhe"],
  slab: ["Slab", "Decke"],
  spacing: ["Spacing", "Achsabstand"],
  steps: ["Steps", "Stufen"],
  storeyHeight: ["Storey height", "Geschosshöhe"],
  storeys: ["Storeys", "Geschosse"],
  thickness: ["Thickness", "Dicke"],
  uvalue: ["U-value", "U-Wert"],
  width: ["Width", "Breite"],
};

/** 🗃️ The context field of the value a bare number sets. */
export const MARKED_VALUE = "markedValue";

/** 🔤️ A typed or authored name reduced to what is compared: lower case, without accents, spaces and punctuation. */
export function foldValueName(text: string): string {
  return text.toLowerCase().replaceAll("ß", "ss").normalize("NFD").replace(/[^\p{L}\p{N}]/gu, "");
}

/** 🏷️ The folded names of a value: its label and its event's label in both languages, and the authored word. */
export function typedValueNames(field: string, event: string): readonly string[] {
  const suffix = event.replace(/^set\./, "");
  return [...(VALUE_NAMES[field] ?? VALUE_NAMES[suffix] ?? []), ...(VALUE_NAMES[suffix] ?? []), suffix].map(foldValueName);
}

/** 🔎️ What a typed name means among named values. */
export type NamedValue = { readonly kind: "one"; readonly event: string } | { readonly kind: "ambiguous"; readonly events: readonly string[] } | { readonly kind: "unknown" };

/** 🔎️ The value with exactly that name, else the only one a name of which starts with it. */
export function namedValue(values: readonly { readonly event: string; readonly names: readonly string[] }[], typed: string): NamedValue {
  const wanted = foldValueName(typed);
  if (!wanted) return { kind: "unknown" };
  const matching = (matches: (name: string) => boolean) => values.filter((value) => value.names.some(matches)).map((value) => value.event);
  let found = matching((name) => name === wanted);
  if (!found.length) found = matching((name) => name.startsWith(wanted));
  if (!found.length) return { kind: "unknown" };
  return found.length === 1 ? { kind: "one", event: found[0]! } : { kind: "ambiguous", events: found };
}

/** 🎛️ One value a state takes by typing; one value of a state is marked. */
export interface TypedValueRow {
  readonly event: string;
  readonly field: string;
  readonly names: readonly string[];
  readonly value: number | null;
  readonly marked: boolean;
}

type Handler = { readonly event: string; readonly transitions: readonly { readonly effects?: readonly unknown[] }[] };

function writtenField(handler: Handler): string | undefined {
  for (const effect of handler.transitions.flatMap((transition) => transition.effects ?? [])) {
    const { mutation, target, value } = effect as { mutation?: string; target?: { segments?: { name?: string }[] }; value?: { kind?: string; name?: string; root?: string } };
    const typed = (value?.kind === "definition" && (value.name === "typedValue" || value.name === "enteredValue")) || (value?.kind === "path" && value.root === "event");
    if (mutation === "assign" && typed) return target?.segments?.[0]?.name;
  }
  return undefined;
}

function finite(value: unknown): number | null {
  return typeof value === "number" && Number.isFinite(value) ? value : null;
}

function heldValue(spec: InteractionSpec, context: Record<string, unknown>, suffix: string, handler: Handler): number | null {
  const field = (name: string | undefined) => (name === undefined ? null : finite(context[name]));
  const defined = (name: string) => (spec.definitions?.some((definition) => definition.name === name) ? finite(evalExpr({ kind: "definition", name }, { context, definitions: interactionDefinitions(spec) })) : null);
  const radius = () => defined("radius") ?? field("radius");
  return field(writtenField(handler)) ?? (suffix === "angle" ? null : defined(suffix)) ?? field(suffix) ?? (suffix === "diameter" && radius() !== null ? radius()! * 2 : null);
}

/** 🎛️ Every value `state` takes, its guarded scalar rows first, then its own `set.` handlers no withheld row names, then its direct distance entry. */
export function offeredTypedValues(spec: InteractionSpec, state: string, context: Record<string, unknown>): readonly TypedValueRow[] {
  const rows: Omit<TypedValueRow, "marked">[] = [];
  const add = (event: string, field: string, value: number | null) => {
    if (rows.every((row) => row.event !== event)) rows.push({ event, field, names: typedValueNames(field, event), value });
  };
  const scalar = mergeInteractionSpatial(spec).scalarEntry;
  const length = interactionLengthEntryForState(spec, state, context);
  const spanned = () => add("set.length", "length", finite(context.length) ?? finite(length?.default));
  for (const row of offeredEntryRows(spec, scalar, state, context)) add(row.event, row.field, finite(context[row.field]) ?? finite(row.default));
  const withheld = new Set(scalar.filter((row) => row.state === state).map((row) => row.event));
  const handlers: readonly Handler[] = (spec.machine.states.find((entry) => entry.name === state)?.on ?? []) as readonly Handler[];
  for (const handler of handlers) {
    if (!handler.event.startsWith("set.") || withheld.has(handler.event)) continue;
    const suffix = handler.event.slice("set.".length);
    if (handler.event === "set.length" && length) spanned();
    else add(handler.event, suffix, heldValue(spec, context, suffix, handler));
  }
  if (length) spanned();
  const marked = Math.max(0, rows.findIndex((row) => row.event === context[MARKED_VALUE]));
  return rows.map((row, index) => ({ ...row, marked: index === marked }));
}

/** 🔢️ The `set.` event a bare number means in `state`, if the state offers a value. */
export function markedTypedValue(spec: InteractionSpec, state: string, context: Record<string, unknown>): string | null {
  return offeredTypedValues(spec, state, context).find((row) => row.marked)?.event ?? null;
}

/** ↕️ The event `step` rows from the mark, around the ends. */
export function steppedTypedValue(spec: InteractionSpec, state: string, context: Record<string, unknown>, step: number): string | null {
  const rows = offeredTypedValues(spec, state, context);
  if (!rows.length) return null;
  const marked = rows.findIndex((row) => row.marked);
  return rows[(((marked + step) % rows.length) + rows.length) % rows.length]!.event;
}

/** ⌨️ A typed `name number` or bare-number line. */
export type TypedLine = { readonly kind: "set"; readonly event: string; readonly value: number } | { readonly kind: "ambiguous"; readonly events: readonly string[] };

const TYPED_NUMBER = /^-?(\d+([.,]\d*)?|[.,]\d+)$/;

/** ⌨️ Reads a line: a bare number sets the marked value; in `name number` the name is the key of a current `set.` transition, else a name or unique name prefix of an offered value, in either language. */
export function readTypedLine(spec: InteractionSpec, state: string, context: Record<string, unknown>, line: string): TypedLine | null {
  const text = line.trim();
  const split = /^(.*\S)\s+(\S+)$/.exec(text);
  const number = split ? split[2]! : text;
  if (!TYPED_NUMBER.test(number)) return null;
  const value = Number(number.replace(",", "."));
  if (!split) {
    const event = markedTypedValue(spec, state, context);
    return event ? { kind: "set", event, value } : null;
  }
  const name = split[1]!;
  const keyed = listKeyedInteractionTransitions(spec, state).find((row) => row.eventKind.startsWith("set.") && row.key.toLowerCase() === name.toLowerCase());
  if (keyed) return { kind: "set", event: keyed.eventKind, value };
  const named = namedValue(offeredTypedValues(spec, state, context), name);
  if (named.kind === "unknown") return null;
  return named.kind === "one" ? { kind: "set", event: named.event, value } : { kind: "ambiguous", events: named.events };
}

