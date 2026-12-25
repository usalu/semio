// #region 🧮️ActionArgumentResolution
/** 🧮️ Resolves staged and default action arguments, then identifies unresolved required arguments. */
import type { ActionArgDef } from "@semio-tech/framework-manifest/action-types-and-semantics";
import type { DialogChoice } from "@semio-tech/framework-manifest/definitions-action-ids-and-shell-brand";

/** 🌱️ `seed` carries a dialog's pre-seeded context args (e.g. a row-scoped `spaceId` that is never a
 * declared, editable form field) through untouched: declared `defs` still resolve staged-then-default
 * as before, but any `seed` key that is not a declared arg id survives into the result unmodified, and
 * a `seed` value for a declared id that the form hasn't staged yet acts as that field's initial value.
 * A dialog with zero declared `defs` (a plain confirm/cancel) passes `seed`+`staged` through wholesale.
 * A non-nullable boolean (a toggle) with neither a staged, seeded nor declared default resolves to `false`: a toggle is never unset. */
export function effectiveActionArgs(defs: readonly ActionArgDef[], staged: Readonly<Record<string, unknown>>, seed?: Readonly<Record<string, unknown>>): Record<string, unknown> {
  if (defs.length === 0) return { ...seed, ...staged };
  const effective: Record<string, unknown> = seed ? { ...seed } : {};
  for (const def of defs) {
    if (Object.prototype.hasOwnProperty.call(staged, def.id)) {
      effective[def.id] = staged[def.id];
    } else if (!Object.prototype.hasOwnProperty.call(effective, def.id)) {
      if (def.default !== undefined && def.default !== null) effective[def.id] = def.default;
      else if (def.schema.kind === "boolean" && !def.nullable) effective[def.id] = false;
    }
  }
  return effective;
}

export function missingRequiredArgs(defs: readonly ActionArgDef[], effective: Readonly<Record<string, unknown>>): string[] {
  return defs
    .filter((def) => def.required)
    .filter((def) => {
      const value = effective[def.id];
      if (value === undefined) return true;
      if (def.schema.kind === "any") return false;
      if (value === null) return true;
      return value === "" && !(def.schema.kind === "string" && def.schema.minLen === 0);
    })
    .map((def) => def.id);
}
/** 🔽️ Closed choices must be selected from their current host-resolved option set. */
export function actionArgRequiresChoice(def: ActionArgDef): boolean {
  return def.schema.kind === "string" && ((def.schema.options?.length ?? 0) > 0 || def.schema.format?.kind === "artifactKind" || def.schema.format?.kind === "surfaceApp");
}

/** 🚫️ Identifies supplied choices absent from the current catalog, including an unavailable catalog. */
export function invalidActionChoiceArgs(defs: readonly ActionArgDef[], effective: Readonly<Record<string, unknown>>): string[] {
  return defs.filter(def => {
    const value = effective[def.id];
    return value !== undefined && value !== null && value !== "" && actionArgRequiresChoice(def)
      && def.schema.kind === "string" && !def.schema.options?.some(option => option.value === value);
  }).map(def => def.id);
}

/** 🧺️ Stages a JSON collection or keeps malformed text for correction. */
export function stagedCollectionValue(text: string): unknown {
  if (text.trim() === "") return undefined;
  try {
    const parsed: unknown = JSON.parse(text);
    return parsed !== null && typeof parsed === "object" ? parsed : text;
  } catch {
    return text;
  }
}

function invalidActionCollectionArgs(defs: readonly ActionArgDef[], effective: Readonly<Record<string, unknown>>): string[] {
  return defs.filter(({ id, nullable, schema }) => {
    const value = effective[id];
    if (value === undefined || (value === null && nullable)) return false;
    if (schema.kind === "object") return value === null || typeof value !== "object" || Array.isArray(value);
    if (schema.kind !== "array") return false;
    return !Array.isArray(value) || (schema.items.kind === "string" && value.some(item => typeof item !== "string"));
  }).map(({ id }) => id);
}

/** 🛑️ Gates staged submission on required presence, collection shape and exact current choice membership. */
export function unresolvedActionArgs(defs: readonly ActionArgDef[], effective: Readonly<Record<string, unknown>>): string[] {
  const unresolved = new Set([...missingRequiredArgs(defs, effective), ...invalidActionChoiceArgs(defs, effective), ...invalidActionCollectionArgs(defs, effective)]);
  return defs.filter(def => unresolved.has(def.id)).map(def => def.id);
}

/** 🧯️ Why a staged argument blocks submission. */
export type UnresolvedActionArgReason = "missing" | "invalidChoice" | "invalidCollection";

/** 🧯️ Maps every unresolved argument id to its {@link UnresolvedActionArgReason}, in declaration order — the per-field twin of {@link unresolvedActionArgs}. */
export function unresolvedActionArgReasons(defs: readonly ActionArgDef[], effective: Readonly<Record<string, unknown>>): Record<string, UnresolvedActionArgReason> {
  const missing = new Set(missingRequiredArgs(defs, effective));
  const invalidChoices = new Set(invalidActionChoiceArgs(defs, effective));
  return Object.fromEntries(unresolvedActionArgs(defs, effective).map(id => [id, missing.has(id) ? "missing" : invalidChoices.has(id) ? "invalidChoice" : "invalidCollection"]));
}

/** 🚧️ The args a dialog `choice` requires that are still unresolved in `effective` — the choice is enabled exactly when this is empty, whatever the submit's own required args; the twin of Rust `DialogChoice::unresolved_args`. */
export function unresolvedDialogChoiceArgs(choice: DialogChoice, defs: readonly ActionArgDef[], effective: Readonly<Record<string, unknown>>): string[] {
  const requires = choice.requires ?? [];
  return unresolvedActionArgs(defs.filter((def) => requires.includes(def.id)).map((def) => ({ ...def, required: true })), effective);
}
/** 📸️ The document's present value of every argument `sources` names, read by RFC 6901 pointer; a `{name}` segment picks the row whose
 * `id` is the value `chosen` holds for argument `name`. A pointer that resolves to no scalar answers nothing, so the declared default stands. */
export function presentActionArgs(sources: Readonly<Record<string, string>>, document: unknown, chosen: Readonly<Record<string, unknown>>): Record<string, unknown> {
  return Object.fromEntries(Object.entries(sources).flatMap(([argument, pointer]) => {
    let value: unknown = document;
    for (const token of pointer.split("/").slice(1)) {
      const name = /^\{(.+)\}$/u.exec(token)?.[1];
      if (name !== undefined) value = Array.isArray(value) ? value.find((row) => (row as { readonly id?: unknown } | null)?.id === chosen[name]) : undefined;
      else {
        const key = token.replace(/~1/gu, "/").replace(/~0/gu, "~");
        value = value !== null && typeof value === "object" && Object.prototype.hasOwnProperty.call(value, key) ? (value as Record<string, unknown>)[key] : undefined;
      }
    }
    if (typeof value === "bigint") value = Number.isSafeInteger(Number(value)) ? Number(value) : undefined;
    return typeof value === "string" || typeof value === "number" || typeof value === "boolean" ? [[argument, value]] : [];
  }));
}
// #endregion 🧮️ActionArgumentResolution
