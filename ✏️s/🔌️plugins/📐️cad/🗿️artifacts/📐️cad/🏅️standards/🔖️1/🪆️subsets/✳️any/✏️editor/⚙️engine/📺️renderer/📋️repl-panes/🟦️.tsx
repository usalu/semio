/** 📋️ The selection attribute, model stats and selection property panes hosted by the REPL.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | renderer}, which re-exports every public name below so import specifiers stay unchanged.
 */

// #region 🔌️Adapters
import {
  Button,
  Checkbox,
  Input,
  reactHostPort,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  SharedBorderRow,
  SharedBorderRowCell,
  SharedBorderRowField,
  SharedBorderRowLabel,
  Fragment,
  type ReactNode
} from "@semio-tech/ui-react";
// #endregion 🔌️Adapters
import { type SpatialObjectRecord } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { type AttributeDefinitionSpec } from "@semio-tech/s-spatial-kernel-ts/geometry/typology";
import { computeStat, formatStatOutputValue, listStatDefinitionsForModelDefinition, objectsForStatCompute, statDefinitionAppliesToScope } from "@semio-tech/s-spatial-kernel-ts/geometry/stats";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { listAttributeDefinitionsForModelDefinitionEntity, attributeDefinitionEditorKind, attributeDefinitionValueOptions, validateAttributeValue } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-ownership";
import { derivePropertyValue, listApplicablePropertyDefinitionsForModelDefinition } from "@semio-tech/s-spatial-kernel-ts/geometry/primitive-document";
import { useCadLabelText, useCadReplLabels } from "../🗣️labels/🟦️.ts";
import { type SelectionTarget } from "@semio-tech/s-spatial-kernel-ts/geometry/selection";
import { type SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { primaryAttributeSelectionTarget } from "../../🎬️actions/🧲️selection-targets/🟦️.ts";
import { cadFieldClass } from "../🎨️style/🟦️.ts";

// #region 🪩️Repl
export interface SelectionAttributesPaneProps {
  readonly model: Model;
  readonly activeModelDefinitionId: string;
  readonly selection: readonly SelectionTarget[];
  readonly selectionCount?: number;
  readonly onModelChange: (model: Model) => void;
}

/** 🔎️ The display-relevant part of an attribute definition's value schema. */
function valueSchema(defn: AttributeDefinitionSpec): { readonly kind?: string; readonly unit?: string; readonly minimum?: number; readonly maximum?: number; readonly optionLabels?: Readonly<Record<string, AttributeDefinitionSpec["label"]>> } {
  return (defn.value ?? {}) as ReturnType<typeof valueSchema>;
}

/** 🧾️ Typed JSON, or the text itself when it does not parse, so validation rejects it. */
function parsedJson(text: string): unknown {
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return text;
  }
}

/** 🏷️ Edits {@link Model.metadata} fields for the primary selection using active model-definition attribute assets. */
export function SelectionAttributesPane({ model, activeModelDefinitionId, selection, selectionCount, onModelChange }: SelectionAttributesPaneProps): ReactNode {
  const labels = useCadReplLabels();
  const labelText = useCadLabelText();
  const target = reactHostPort.useMemo(() => primaryAttributeSelectionTarget(selection), [selection]);
  const definitions = reactHostPort.useMemo(() => (target ? listAttributeDefinitionsForModelDefinitionEntity(activeModelDefinitionId, target.kind) : []), [activeModelDefinitionId, target]);
  if (!target) {
    return (
      <SharedBorderRowCell className="text-muted-foreground block text-xs leading-snug">
        {labels.selectToEditAttributes(activeModelDefinitionId)}
      </SharedBorderRowCell>
    );
  }
  if (!definitions.length) {
    return (
      <SharedBorderRowCell className="text-muted-foreground block text-xs leading-snug">
        {labels.noAttributeDefinitions(labels.primitiveKind(target.kind))}
      </SharedBorderRowCell>
    );
  }
  const fields = model.metadata.get(target.id) ?? {};
  const count = selectionCount ?? selection.length;
  const setField = (defn: AttributeDefinitionSpec, value: unknown) => {
    if (!validateAttributeValue(defn, value)) return;
    model.metadata.setField(target.id, defn.field, value);
    onModelChange(model);
  };
  const clearField = (defn: AttributeDefinitionSpec) => {
    model.metadata.deleteField(target.id, defn.field);
    onModelChange(model);
  };
  const fieldRow = (defn: AttributeDefinitionSpec, current: unknown, control: ReactNode, controlId: string) => (
    <SharedBorderRow key={defn.id}>
      <SharedBorderRowLabel htmlFor={controlId}>{[labelText(defn.label), valueSchema(defn).unit === "1" ? "" : valueSchema(defn).unit].filter(Boolean).join(", ")}</SharedBorderRowLabel>
      {control}
      {current !== undefined ? (
        <Button id={`cad.attribute.${defn.id}.clear`} type="button" variant="outline" icon="x" className="flex-none h-auto px-half py-0 text-2xs" aria-label={labels.clearField(labelText(defn.label))} onClick={() => clearField(defn)}>
          {labels.clear}
        </Button>
      ) : null}
    </SharedBorderRow>
  );
  return (
    <SharedBorderRow orientation="vertical" className="text-xs">
      <SharedBorderRowCell className="block">
        <span className="text-foreground block text-sm font-semibold">{labels.attributes}</span>
        <span className="text-muted-foreground block text-2xs">
          {labels.primitiveKind(target.kind)} · <code className="text-foreground">{target.id}</code>
          {count > 1 ? ` · ${labels.selected(count)}` : ""}
        </span>
      </SharedBorderRowCell>
      {definitions.map((defn) => {
        const editor = attributeDefinitionEditorKind(defn);
        const current = fields[defn.field];
        if (editor === "enum") {
          const options = attributeDefinitionValueOptions(defn) ?? [];
          return fieldRow(
            defn,
            current,
            <Select
              id={`cad.attribute.${defn.id}`}
              value={typeof current === "string" ? current : ""}
              onValueChange={(value) => setField(defn, value)}
            >
              <SelectTrigger className={`${cadFieldClass} flex-1`}>
                <SelectValue placeholder="—" />
              </SelectTrigger>
              <SelectContent>
                {options.map((option) => (
                  <SelectItem key={option} value={option}>
                    {valueSchema(defn).optionLabels?.[option] ? labelText(valueSchema(defn).optionLabels![option]!) : option}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>,
            `cad.attribute.${defn.id}-trigger`,
          );
        }
        if (editor === "number") {
          return fieldRow(
            defn,
            current,
            <Input
              id={`cad.attribute.${defn.id}`}
              type="number"
              min={valueSchema(defn).minimum}
              max={valueSchema(defn).maximum}
              className={cadFieldClass}
              value={typeof current === "number" ? current : ""}
              lazy
              onLazyChange={(text) => {
                if (text === "") clearField(defn);
                else setField(defn, Number(text));
              }}
            />,
            `cad.attribute.${defn.id}`,
          );
        }
        if (editor === "boolean") {
          return fieldRow(
            defn,
            current,
            <SharedBorderRowField>
              <Checkbox id={`cad.attribute.${defn.id}`} checked={current === true} onChange={(event) => setField(defn, event.target.checked)} />
              {labels.enabled}
            </SharedBorderRowField>,
            `cad.attribute.${defn.id}`,
          );
        }
        return fieldRow(
          defn,
          current,
          <Input
            id={`cad.attribute.${defn.id}`}
            type="text"
            className={cadFieldClass}
            value={typeof current === "string" ? current : current === undefined || current === null ? "" : JSON.stringify(current)}
            lazy
            onLazyChange={(text) => {
              if (!text) clearField(defn);
              else setField(defn, valueSchema(defn).kind === "vector" ? parsedJson(text) : text);
            }}
          />,
          `cad.attribute.${defn.id}`,
        );
      })}
    </SharedBorderRow>
  );
}

export interface SelectionPropertiesPaneProps {
  readonly model: Model;
  readonly kernel: SpatialKernel;
  readonly activeModelDefinitionId: string;
  readonly selection: readonly SelectionTarget[];
  readonly selectionCount?: number;
}

/** 📐️ Displays derived property values for the primary object selection using scoped property definitions. */
export interface ModelStatsPaneProps {
  readonly model: Model;
  readonly kernel: SpatialKernel;
  readonly activeModelDefinitionId: string;
  readonly selection: readonly SelectionTarget[];
  readonly selectionCount?: number;
}

/** 📊️ Displays live model-definition stats for whole-model and selection scopes. */
export function ModelStatsPane({ model, kernel, activeModelDefinitionId, selection, selectionCount }: ModelStatsPaneProps): ReactNode {
  const labels = useCadReplLabels();
  const labelText = useCadLabelText();
  const definitions = reactHostPort.useMemo(() => listStatDefinitionsForModelDefinition(activeModelDefinitionId), [activeModelDefinitionId]);
  const selectionObjects = reactHostPort.useMemo(() => {
    const objectTargets = selection.filter((row) => row.kind === "object");
    return objectTargets.map((row) => model.objects[row.id]).filter((row): row is SpatialObjectRecord => row !== undefined);
  }, [model, selection]);
  const [values, setValues] = reactHostPort.useState<Readonly<Record<string, Readonly<Record<string, Record<string, number>>>>>>({});
  reactHostPort.useEffect(() => {
    if (!definitions.length) {
      setValues({});
      return;
    }
    let cancelled = false;
    void (async () => {
      const next: Record<string, Record<string, Record<string, number>>> = {};
      for (const defn of definitions) {
        const scoped: Record<string, Record<string, number>> = {};
        for (const scope of ["model", "selection"] as const) {
          if (!statDefinitionAppliesToScope(defn, scope)) continue;
          if (scope === "selection" && selectionObjects.length === 0) continue;
          const objects = objectsForStatCompute(model, activeModelDefinitionId, defn, scope, selectionObjects);
          scoped[scope] = await computeStat(defn, { model, kernel, modelDefinitionId: activeModelDefinitionId, scope, objects });
        }
        next[defn.id] = scoped;
      }
      if (!cancelled) setValues(next);
    })();
    return () => {
      cancelled = true;
    };
  }, [activeModelDefinitionId, definitions, kernel, model, selectionObjects]);
  if (!definitions.length) return null;
  const count = selectionCount ?? selection.length;
  return (
    <div className="flex flex-col gap-single text-xs">
      <span className="text-foreground text-sm font-semibold">{labels.stats}</span>
      {definitions.map((defn) => (
        <div key={defn.id} className="flex flex-col gap-half">
          <span className="font-medium">{labelText(defn.label)}</span>
          {statDefinitionAppliesToScope(defn, "model") ? (
            <div className="flex flex-col gap-half">
              <span className="text-muted-foreground text-2xs">{labels.model}</span>
              <div className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-single gap-y-half">
                {defn.outputs.map((output) => (
                  <Fragment key={`${defn.id}:model:${output.key}`}>
                    <span>{labelText(output.label)}</span>
                    <span className="text-element text-right tabular-nums">
                      {formatStatOutputValue(values[defn.id]?.model?.[output.key] ?? 0, output.format)}
                      {output.unit ? ` ${output.unit}` : ""}
                    </span>
                  </Fragment>
                ))}
              </div>
            </div>
          ) : null}
          {statDefinitionAppliesToScope(defn, "selection") && selectionObjects.length > 0 ? (
            <div className="flex flex-col gap-half">
              <span className="text-muted-foreground text-2xs">{labels.selection}{count > 1 ? ` · ${labels.selected(count)}` : ""}</span>
              <div className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-single gap-y-half">
                {defn.outputs.map((output) => (
                  <Fragment key={`${defn.id}:selection:${output.key}`}>
                    <span>{labelText(output.label)}</span>
                    <span className="text-element text-right tabular-nums">
                      {formatStatOutputValue(values[defn.id]?.selection?.[output.key] ?? 0, output.format)}
                      {output.unit ? ` ${output.unit}` : ""}
                    </span>
                  </Fragment>
                ))}
              </div>
            </div>
          ) : null}
        </div>
      ))}
    </div>
  );
}

export function SelectionPropertiesPane({ model, kernel, activeModelDefinitionId, selection, selectionCount }: SelectionPropertiesPaneProps): ReactNode {
  const labels = useCadReplLabels();
  const labelText = useCadLabelText();
  const objectRow = reactHostPort.useMemo(() => {
    const objectTarget = selection.find((row) => row.kind === "object");
    return objectTarget ? (model.objects[objectTarget.id] ?? null) : null;
  }, [model, selection]);
  const definitions = reactHostPort.useMemo(() => (objectRow ? listApplicablePropertyDefinitionsForModelDefinition(activeModelDefinitionId, model, objectRow) : []), [activeModelDefinitionId, model, objectRow]);
  const [values, setValues] = reactHostPort.useState<Readonly<Record<string, Record<string, unknown>>>>({});
  reactHostPort.useEffect(() => {
    if (!objectRow || !definitions.length) {
      setValues({});
      return;
    }
    let cancelled = false;
    void (async () => {
      const next: Record<string, Record<string, unknown>> = {};
      for (const defn of definitions) {
        next[defn.id] = await derivePropertyValue(defn, { model, kernel, object: objectRow });
      }
      if (!cancelled) setValues(next);
    })();
    return () => {
      cancelled = true;
    };
  }, [definitions, kernel, model, objectRow]);
  if (!objectRow || !definitions.length) return null;
  const count = selectionCount ?? selection.length;
  return (
    <div className="flex flex-col gap-single text-xs">
      <span className="text-foreground text-sm font-semibold">{labels.properties}</span>
      <span className="text-muted-foreground text-2xs">
        {labels.objectWord} · <code className="text-foreground">{objectRow.id}</code>
        {count > 1 ? ` · ${labels.selected(count)}` : ""}
      </span>
      {definitions.map((defn) => (
        <div key={defn.id} className="flex flex-col gap-half">
          <span>{labelText(defn.label)}</span>
          <pre className="text-muted-foreground m-0 overflow-auto text-2xs">{JSON.stringify(values[defn.id] ?? {}, null, 2)}</pre>
        </div>
      ))}
    </div>
  );
}
// #endregion 🪩️Repl
