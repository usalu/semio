/** 🔗️ Stable field addresses connect authored controls, labels and validation messages. */
export interface FieldAssociation {
  readonly target?: string;
  readonly label?: string;
  readonly description?: string;
  readonly error?: string;
  readonly describedBy?: string;
}

export function fieldAssociation(id?: string, controlId?: string | null, hasDescription = false, hasError = false): FieldAssociation {
  const target = controlId === null ? undefined : controlId || (id ? `${id}.control` : undefined);
  const description = id && hasDescription ? `${id}.description` : undefined;
  const error = id && hasError ? `${id}.error` : undefined;
  const describedBy = [description, error].filter(Boolean).join(" ") || undefined;
  return { ...(target ? { target } : {}), ...(id ? { label: `${id}.label` } : {}), ...(description ? { description } : {}), ...(error ? { error } : {}), ...(describedBy ? { describedBy } : {}) };
}

/** 🧷️ The description, required and validity state a surrounding field hands to its control. */
export interface ControlFieldState {
  readonly "aria-describedby"?: string;
  readonly "aria-required"?: boolean;
  readonly "aria-invalid"?: boolean;
  readonly "aria-errormessage"?: string;
}

/** 🚨️ Merges a control's own refusal into its field's state; `announce` is false when the field's error already says it. */
export function controlFieldValidation(field: ControlFieldState, refused: boolean, refusalId: string | undefined, message: string | null | undefined, fieldError: string | null | undefined, ...extra: readonly (string | undefined)[]) {
  const own = message ? refusalId : undefined;
  return {
    "aria-required": field["aria-required"] || undefined,
    "aria-invalid": refused || field["aria-invalid"] || undefined,
    "aria-errormessage": own ?? field["aria-errormessage"],
    "aria-describedby": [field["aria-describedby"], own, ...extra].filter(Boolean).join(" ") || undefined,
    announce: !message || message !== fieldError?.trim(),
  };
}
