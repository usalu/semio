/** 🧱️ The form model the mutations edit and the validation, definition and response parsers read: expressions, questions, options, vector fields and steps. */

import type { IntrinsicValue as DslValue } from "@semio-tech/framework/value/schema";

export type{IntrinsicValue as DslValue}from"@semio-tech/framework/value/schema";

export interface FormQuestionOption {
  value: string;
  label: string;
  src?: string;
}

/** 📏️ Optional answer bounds of one question; lengths count Unicode scalar values and `message` replaces every error text but `required`. */
export interface FormQuestionRules {
  minLength?: number;
  maxLength?: number;
  pattern?: string;
  minSelected?: number;
  maxSelected?: number;
  earliest?: string;
  latest?: string;
  message?: string;
}

export interface FormVectorField {
  key: string;
  label?: string;
  value?: number;
}

export type FormExpr =
  | { kind: 'const'; value: DslValue }
  | { kind: 'var'; name: string }
  | { kind: 'eq'; left: FormExpr; right: FormExpr }
  | { kind: 'and'; items: FormExpr[] }
  | { kind: 'or'; items: FormExpr[] }
  | { kind: 'truthy'; expr: FormExpr }
  | { kind: 'not'; expr: FormExpr }
  | { kind: 'greater'; left: FormExpr; right: FormExpr }
  | { kind: 'less'; left: FormExpr; right: FormExpr }
  | { kind: 'contains'; left: FormExpr; right: FormExpr }
  | { kind: 'add' | 'subtract' | 'multiply' | 'divide'; left: FormExpr; right: FormExpr }
  | { kind: 'concat'; items: FormExpr[] };

/** 💯️ What one question is worth and the answer that earns it. */
export interface FormQuestionScore { points: number; correct: DslValue }

export interface FormQuestion {
  id: string;
  label: string;
  kind: string;
  description?: string;
  required?: boolean;
  placeholder?: string;
  default?: DslValue;
  min?: number;
  max?: number;
  step?: number;
  unit?: string;
  text?: string;
  options?: FormQuestionOption[];
  fields?: FormVectorField[];
  schema?: string;
  src?: string;
  accept?: string;
  exampleId?: string;
  params?: DslValue;
  condition?: FormExpr;
  rules?: FormQuestionRules;
  appearance?: string;
  allowOther?: boolean;
  rows?: FormQuestionOption[];
  alt?: string;
  expression?: FormExpr;
  score?: FormQuestionScore;
}

export interface FormStep {
  id: string;
  title: string;
  description?: string;
  blocks: FormQuestion[];
  condition?: FormExpr;
}

/** 🧺️ The question kinds the form itself answers; every other kind is an extension. */
export const FORM_BUILTIN_KINDS = ["text", "longText", "number", "slider", "boolean", "single", "multi", "date", "color", "vector", "note", "image", "file", "email", "url", "phone", "time", "dateTime", "rating", "scale", "ranking", "matrix", "signature", "calculated"] as const;
