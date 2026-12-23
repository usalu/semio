/** 🎛️ Which unwired operator inputs of the drawn graph a person can edit in place, with which control, on which published port row, and what a typed text means. A numeric port without a declared control gets a number field.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. Controls come from the installed extensions' manifests.
 */

import { type AppCatalogue, type AppCatalogueControlKind, type NodeGraphScene } from "@semio-tech/framework";
import type { CanvasLabelFrame } from "../🔤️canvas-labels/🟦️.ts";
import { catalogueText, catalogueTranslations } from "../🧩️extension-texts/🟦️.ts";
import { portHandleId, portValueTypes } from "../🧰️graph-core/🟦️.ts";

export type OperatorInputValue = string | number | boolean;

export type OperatorInputEditor = {
  readonly key: string;
  readonly nodeId: string;
  readonly port: string;
  readonly kind: AppCatalogueControlKind;
  readonly name: string;
  readonly value: OperatorInputValue | null;
  readonly min?: number;
  readonly max?: number;
  readonly step?: number;
  readonly choices: readonly { readonly value: string; readonly label: string }[];
  readonly accept: readonly string[];
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
};

type Snapshot = {
  readonly widgets?: readonly { readonly id?: string; readonly kind?: string; readonly neuronKind?: string; readonly params?: Readonly<Record<string, unknown>> }[];
  readonly synapses?: readonly { readonly to?: string; readonly toPort?: string }[];
};

/** 📦️ The longest file content one input value carries. */
export const OPERATOR_INPUT_FILE_LIMIT = 4 * 1024 * 1024;

function parseSnapshot(json: string | null | undefined): Snapshot {
  try {
    const value = json ? (JSON.parse(json) as unknown) : null;
    return value && typeof value === "object" ? (value as Snapshot) : {};
  } catch {
    return {};
  }
}

/** 🔣️ The literal a stored param holds, whether it is stored bare or as a `{ $schema, value }` dictionary. */
function storedValue(stored: unknown): OperatorInputValue | null {
  const value = stored && typeof stored === "object" ? (stored as { readonly value?: unknown }).value : stored;
  return typeof value === "string" || typeof value === "number" || typeof value === "boolean" ? value : null;
}

/** 🗂️ One editor per published input port row whose operator declares a control, or whose port takes a number, and which no wire feeds. */
export function operatorInputEditors(frame: CanvasLabelFrame, size: { readonly w: number; readonly h: number }, hostSnapshotJson: string | null | undefined, catalogue: AppCatalogue | undefined, language: string, nodes: NonNullable<NodeGraphScene["nodes"]> = []): readonly OperatorInputEditor[] {
  const controls = new Map((catalogue?.extensions ?? []).flatMap((extension) => extension.controls ?? []).map((control) => [`${control.operator}\n${control.channel}`, control]));
  const numeric = new Set(nodes.flatMap((node) => node.inputs.filter((port) => portValueTypes(port).join(",") === "number").map((port) => `${node.id}\n${port.code ?? portHandleId(port)}`)));
  if (controls.size === 0 && numeric.size === 0) return [];
  const snapshot = parseSnapshot(hostSnapshotJson);
  const widgets = new Map((snapshot.widgets ?? []).map((widget) => [widget.id, widget]));
  const wired = new Set((snapshot.synapses ?? []).map((wire) => `${wire.to}\n${wire.toPort}`));
  const translations = catalogueTranslations(catalogue);
  const { camera } = frame;
  return frame.labels.flatMap((row): OperatorInputEditor[] => {
    const widget = widgets.get(row.id);
    if (row.role !== "port" || row.side !== "input" || row.ghost || row.opacity < 0.5 || !row.port || widget?.kind !== "neuron" || wired.has(`${row.id}\n${row.port}`)) return [];
    const declared = controls.get(`${widget.neuronKind}\n${row.port}`);
    const control: NonNullable<typeof declared> | undefined = declared ?? (numeric.has(`${row.id}\n${row.port}`) ? { operator: widget.neuronKind ?? "", channel: row.port, kind: "number" } : undefined);
    if (!control) return [];
    const translation = translations.get(control.operator);
    const channel = translation?.channels?.[row.port];
    const stored = widget.params?.[row.port];
    const anchor = (row.x - camera.x) * camera.zoom + size.w / 2;
    return [{
      key: `${row.id}/${row.port}`,
      nodeId: row.id,
      port: row.port,
      kind: control.kind,
      name: channel ? catalogueText(channel, language) : row.text,
      value: storedValue(stored),
      ...(control.min === undefined ? {} : { min: control.min }),
      ...(control.max === undefined ? {} : { max: control.max }),
      ...(control.step === undefined ? {} : { step: control.step }),
      choices: (control.choices ?? []).map((value) => ({ value, label: translation?.choices?.[value] ? catalogueText(translation.choices[value], language) : value })),
      accept: control.accept ?? [],
      left: row.align === "left" ? anchor : row.align === "center" ? anchor - row.w / 2 : anchor - row.w,
      top: (row.y - camera.y) * camera.zoom + size.h / 2 - row.h / 2,
      width: row.w,
      height: row.h,
    }];
  });
}

/** 🔢️ The value a typed text means for a control; `null` resets to the operator's default, `undefined` is refused. */
export function operatorInputValue(editor: Pick<OperatorInputEditor, "kind" | "min" | "max" | "choices">, text: string): OperatorInputValue | null | undefined {
  if (editor.kind === "text") return text;
  if (text.trim() === "") return null;
  if (editor.kind === "number" || editor.kind === "slider") {
    const value = Number(text.trim().replace(",", "."));
    return Number.isFinite(value) ? Math.min(editor.max ?? value, Math.max(editor.min ?? value, value)) : undefined;
  }
  if (editor.kind === "color") return /^#[0-9a-f]{6}$/i.test(text) ? text.toLowerCase() : undefined;
  if (editor.kind === "date") return /^\d{4}-\d{2}-\d{2}$/.test(text) ? text : undefined;
  if (editor.kind === "choice") return editor.choices.some((choice) => choice.value === text) ? text : undefined;
  return undefined;
}

/** 👆️ The value one activation of a switch or a button means; `null` for controls that open an editor instead. */
export function operatorInputPress(editor: Pick<OperatorInputEditor, "kind" | "value">): OperatorInputValue | null {
  if (editor.kind === "toggle") return editor.value !== true;
  return editor.kind === "button" ? (typeof editor.value === "number" ? editor.value : 0) + 1 : null;
}
