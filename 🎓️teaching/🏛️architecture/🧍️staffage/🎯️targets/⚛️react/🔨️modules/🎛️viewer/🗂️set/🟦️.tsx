/** 🗂️ A house is read drawing by drawing: the drawing set grouped into 3D, plans, sections and elevations with exactly one selection, the way to the next and the previous sheet, and every sheet as a tile.
 * @see ../🟦️.tsx — the viewer that shows the chosen sheet */
import { useEffect, useState, type ReactElement } from "react";
import { depictDrawing } from "@teaching/staffage";
import type { ArchitecturalDrawing, Asset, DrawingScene, EvaluationQuery, Slug } from "@teaching/staffage";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Button, ButtonGroup, CardGrid, CardGridCell, Column, Group, ProgressNotice, Segmented, SharedBorderRow, SharedBorderRowCell } from "../../🪟️chrome/🟦️.tsx";
import { depictionOptions, inlineSvg, type DepictionRequest } from "../../🧮️pipeline/🟦️.ts";
import { VIEWPOINT_NAMES } from "../../🔭️viewpoints/🟦️.ts";

/** 🎯️ One selection of a drawing set: a view in space or one authored sheet. */
export type DrawingChoice = "model" | "axonometric" | Slug;

const SPATIAL = ["model", "axonometric"] as const;
const GROUPS = [
  { key: "plans", kinds: ["floor-plan", "roof-plan", "site-plan"] },
  { key: "sections", kinds: ["section"] },
  { key: "elevations", kinds: ["elevation"] },
] as const;

/** 🗃️ The sheets of a set in reading order, grouped; empty groups are left out. */
export const drawingGroups = (drawings: readonly ArchitecturalDrawing[]) => GROUPS.map(({ key, kinds }) => ({ key, drawings: drawings.filter((drawing) => (kinds as readonly string[]).includes(drawing.kind)) })).filter((group) => group.drawings.length > 0);

/** 🔢️ The order next and previous walk: the views in space, then the plans, sections and elevations. */
export const drawingSequence = (drawings: readonly ArchitecturalDrawing[]): readonly DrawingChoice[] => [...SPATIAL, ...drawingGroups(drawings).flatMap((group) => group.drawings.map((drawing) => drawing.id))];

/** ⏭️ The neighbour of `value` in the sequence, around both ends; from outside the sequence, its first sheet or its last. */
export function stepDrawing(sequence: readonly DrawingChoice[], value: DrawingChoice | null, by: 1 | -1): DrawingChoice {
  const at = value === null ? -1 : sequence.indexOf(value);
  return at < 0 ? sequence[by > 0 ? SPATIAL.length : sequence.length - 1]! : sequence[(at + by + sequence.length) % sequence.length]!;
}

/** 🎛️ The grouped chooser of a set: one radio group per kind, at most one radio checked in all of them. */
export function DrawingChooser(props: { readonly drawings: readonly ArchitecturalDrawing[]; readonly value: DrawingChoice | null; readonly onPick: (choice: DrawingChoice) => void }): ReactElement {
  const { t, language } = useArchive();
  return (
    <Group stacked legend={t("viewer.drawings")}>
      <Segmented data={{ "data-drawing-group": "spatial" }} label={t("viewer.group.spatial")} value={props.value} onChange={props.onPick} options={SPATIAL.map((view) => ({ value: view as DrawingChoice, label: VIEWPOINT_NAMES[view][language] }))} />
      {drawingGroups(props.drawings).map((group) => (
        <Segmented key={group.key} data={{ "data-drawing-group": group.key }} label={t(`viewer.group.${group.key}`)} value={props.value} onChange={props.onPick} options={group.drawings.map((drawing) => ({ value: drawing.id as DrawingChoice, label: drawing.title[language], title: drawing.title[language] }))} />
      ))}
    </Group>
  );
}

/** 👣️ Previous and next sheet, the name of the one shown and the toggle of the overview of all sheets. */
export function DrawingStepper(props: { readonly drawings: readonly ArchitecturalDrawing[]; readonly value: DrawingChoice | null; readonly sheets: boolean; readonly onStep: (by: 1 | -1) => void; readonly onSheets: () => void }): ReactElement {
  const { t, language } = useArchive();
  const { value } = props;
  const sequence = drawingSequence(props.drawings);
  const title = value === "model" || value === "axonometric" ? VIEWPOINT_NAMES[value][language] : props.drawings.find((drawing) => drawing.id === value)?.title[language] ?? t(props.sheets ? "viewer.sheets" : "viewer.drawingNone");
  const at = value === null ? -1 : sequence.indexOf(value);
  return (
    <SharedBorderRow data-drawing-stepper="">
      <ButtonGroup below="never">
        <Button grouped icon="chevron-left" aria-label={t("viewer.previousSheet")} title={t("viewer.previousSheet")} aria-keyshortcuts="PageUp" onClick={() => props.onStep(-1)} />
        <Button grouped icon="chevron-right" aria-label={t("viewer.nextSheet")} title={t("viewer.nextSheet")} aria-keyshortcuts="PageDown" onClick={() => props.onStep(1)} />
      </ButtonGroup>
      <SharedBorderRowCell role="status" aria-live="polite" className="min-w-0 flex-1 items-center justify-between gap-double px-double text-sm">
        <span className="min-w-0 truncate" title={title}>{title}</span>
        {at < 0 ? null : <span className="shrink-0 font-mono text-xs text-muted-foreground">{t("viewer.sheetOf", { at: at + 1, count: sequence.length })}</span>}
      </SharedBorderRowCell>
      <ButtonGroup below="never">
        <Button grouped icon="layout-grid" aria-pressed={props.sheets} aria-label={t("viewer.sheets")} title={t("viewer.sheets")} onClick={props.onSheets}><span className="hidden sm:inline">{t("viewer.sheets")}</span></Button>
      </ButtonGroup>
    </SharedBorderRow>
  );
}

type Drawn = { readonly scene: DrawingScene } | { readonly error: string };

/** 🖼️ Every sheet of the set as a tile, drawn one after the other with progress and cancellation; a tile opens its sheet. */
export function DrawingSheets(props: { readonly asset: Asset; readonly scale: number; readonly drawings: readonly ArchitecturalDrawing[]; readonly options: Omit<DepictionRequest, "viewpoint">; readonly query: EvaluationQuery; readonly ground: string; readonly onPick: (choice: DrawingChoice) => void }): ReactElement {
  const { asset, scale, drawings, options, query } = props;
  const { t, language } = useArchive();
  const key = `${asset.id}:${scale}:${JSON.stringify(options)}:${JSON.stringify(query)}`;
  const [done, setDone] = useState<{ readonly key: string; readonly drawn: readonly Drawn[] }>({ key, drawn: [] });
  const [cancelled, setCancelled] = useState(false);
  const drawn = done.key === key ? done.drawn : [];
  const ordered = drawingGroups(drawings).flatMap((group) => group.drawings);
  useEffect(() => {
    const next = ordered[drawn.length];
    if (next === undefined || cancelled) return;
    const timer = setTimeout(() => {
      let sheet: Drawn;
      try {
        sheet = { scene: depictDrawing(asset, scale, next.id, { ...depictionOptions({ ...options, viewpoint: next.viewpoint }), query }) };
      } catch (error) {
        sheet = { error: error instanceof Error ? error.message : String(error) };
      }
      setDone({ key, drawn: [...drawn, sheet] });
    }, 0);
    return () => clearTimeout(timer);
  }, [key, drawn.length, cancelled]);
  return (
    <Column data-drawing-sheets="">
      {cancelled ? <Button icon="rotate-cw" onClick={() => setCancelled(false)}>{t("action.retry")}</Button> : drawn.length < ordered.length ? <ProgressNotice label={t("viewer.sheetsDrawing")} done={drawn.length} total={ordered.length} cancelLabel={t("action.cancel")} onCancel={() => setCancelled(true)} /> : null}
      <CardGrid as="ul" minColumn="15rem" className="m-0 list-none">
        {ordered.map((drawing, index) => {
          const sheet = drawn[index];
          return (
            <CardGridCell as="li" key={drawing.id}>
              <button type="button" data-sheet={drawing.id} onClick={() => props.onPick(drawing.id)} className="flex w-full min-w-0 flex-col border-0 bg-transparent p-0 text-left text-foreground hover:bg-hover-interactive-fill">
                <span aria-hidden="true" className="block aspect-[4/3] w-full overflow-hidden p-single" style={{ backgroundColor: props.ground }} {...(sheet !== undefined && "scene" in sheet ? { dangerouslySetInnerHTML: { __html: inlineSvg(sheet.scene) } } : {})} />
                <span className="px-double py-single text-xs">{drawing.title[language]}{sheet !== undefined && "error" in sheet ? ` · ${t("viewer.drawingFailed", { reason: sheet.error })}` : ""}</span>
              </button>
            </CardGridCell>
          );
        })}
      </CardGrid>
    </Column>
  );
}
