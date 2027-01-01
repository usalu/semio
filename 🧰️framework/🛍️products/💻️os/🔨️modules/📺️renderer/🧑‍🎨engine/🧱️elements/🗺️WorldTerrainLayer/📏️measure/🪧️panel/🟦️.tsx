/** 📏️ The DOM panel of the measure utility: points, lengths, heights, area and volumes in words, the elevation profile with its table and the copy as CSV. Mount it outside the 3D canvas, beside the layer's host. */
import { writeSystemClipboardText } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import { editorWindowOwnsEvent } from "../../../⌨️editor-input/🟦️.ts";
import { SharedBorderRow } from "@semio-tech/ui-react";
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { parseTerrainDegrees, parseTerrainMeasureGrid, terrainElevationAt, type TerrainMeasureGrid } from "../🟦️.ts";
import { terrainMeasureCsv } from "../📋️csv/🟦️.ts";
import type { TerrainMeasureStore } from "../🗂️store/🟦️.ts";
import { terrainPath, terrainPointName, type TerrainPath } from "../🛤️path/🟦️.ts";
import { TerrainProfile } from "./📈️profile/🟦️.tsx";
import { terrainMeasureWords, type TerrainMeasureWords } from "./🗣️words/🟦️.ts";

const BUTTON = "w-full shrink-0 px-single text-left hover:bg-muted focus-visible:outline focus-visible:outline-2 disabled:opacity-50 pointer-coarse:min-h-11 pointer-coarse:min-w-11";
const INPUT = "w-full min-w-0 bg-background focus-visible:outline focus-visible:outline-2 pointer-coarse:min-h-11";
const SUMMARY = "cursor-pointer px-single py-1 pointer-coarse:py-3";
const CONTROLS = "button, input, select, textarea, summary, a, [contenteditable]";

function Coordinates({ store, words }: { readonly store: TerrainMeasureStore; readonly words: TerrainMeasureWords }) {
  const [values, setValues] = useState<readonly string[]>(["", ""]);
  const [submitted, setSubmitted] = useState(false);
  const latitude = parseTerrainDegrees(values[0]!, 90);
  const longitude = parseTerrainDegrees(values[1]!, 180);
  const invalid = submitted && (latitude === null || longitude === null);
  const errorId = useId();
  return (
    <form
      data-shared-border-cells="" data-orientation="vertical" className="flex min-w-0 flex-col"
      onSubmit={(event) => {
        event.preventDefault();
        if (latitude === null || longitude === null) return setSubmitted(true);
        setSubmitted(false);
        store.pick([longitude, latitude]);
        setValues(["", ""]);
      }}
    >
      <SharedBorderRow framed={false} wrap data-shared-border-cell="">
        {(["latitude", "longitude"] as const).map((axis, index) => (
          <label key={axis} data-shared-border-cell="" className="flex min-w-0 flex-[1_1_50%] flex-col px-single">
            {words.text(axis)}
            <input type="text" inputMode="decimal" className={INPUT} value={values[index]} aria-invalid={invalid && [latitude, longitude][index] === null || undefined} aria-describedby={invalid && [latitude, longitude][index] === null ? errorId : undefined} onChange={(event) => setValues(values.map((value, at) => at === index ? event.target.value : value))} />
          </label>
        ))}
      </SharedBorderRow>
      <button type="submit" data-shared-border-cell="" className={BUTTON}>{words.text("add")}</button>
      <p id={errorId} role="alert" className="m-0 px-single">{invalid ? words.text("invalid") : ""}</p>
    </form>
  );
}

function Reference({ store, words }: { readonly store: TerrainMeasureStore; readonly words: TerrainMeasureWords }) {
  const [value, setValue] = useState(() => store.get().reference?.toString() ?? "");
  const height = /^\s*[+-]?(\d+([.,]\d*)?|[.,]\d+)\s*$/u.test(value) ? Number(value.trim().replace(",", ".")) : null;
  const invalid = value.trim() !== "" && height === null;
  const id = useId();
  return (
    <div data-shared-border-cell="" className="shrink-0 px-single">
      <label className="flex flex-col">
        {words.text("referenceInput")}
        <input type="text" inputMode="decimal" className={INPUT} value={value} aria-invalid={invalid || undefined} aria-describedby={id} onChange={(event) => {
          setValue(event.target.value);
          const next = event.target.value.trim().replace(",", ".");
          if (next === "") store.referTo(null);
          else if (Number.isFinite(Number(next))) store.referTo(Number(next));
        }} />
      </label>
      <span id={id}>{words.text(invalid ? "invalidReference" : "mean")}</span>
    </div>
  );
}

function Legs({ path, words }: { readonly path: TerrainPath; readonly words: TerrainMeasureWords }) {
  return (
    <details data-shared-border-cell="" className="shrink-0">
      <summary className={SUMMARY}>{words.text("segments")}</summary>
      <table className="w-full">
        <thead><tr><th scope="col" className="text-left">{words.text("segment")}</th><th scope="col" className="text-right">{words.text("ground")}</th><th scope="col" className="text-right">{words.text("straight")}</th></tr></thead>
        <tbody>
          {path.legs.map((leg, index) => (
            <tr key={index}><th scope="row" className="text-left font-normal">{terrainPointName(index)}–{terrainPointName(path.area && index === path.legs.length - 1 ? 0 : index + 1)}</th><td className="text-right">{words.metres(leg.ground)}</td><td className="text-right">{words.metres(leg.straight)}</td></tr>
          ))}
        </tbody>
      </table>
    </details>
  );
}

function CopyValues({ grid, store, path, words, copy }: { readonly grid: TerrainMeasureGrid; readonly store: TerrainMeasureStore; readonly path: TerrainPath; readonly words: TerrainMeasureWords; readonly copy?: (text: string) => Promise<void> }) {
  const revision = useRef(0);
  const [outcome, setOutcome] = useState<"copied" | "copyFailed" | null>(null);
  useLayoutEffect(() => {
    setOutcome(null);
    return () => { revision.current++; };
  }, [grid, path, store]);
  return (
    <div data-shared-border-cell="" className="shrink-0">
      <button type="button" className={BUTTON} onClick={() => {
        const selected = ++revision.current;
        const current = () => revision.current === selected;
        const text = terrainMeasureCsv(grid, store.get().points, path, words.csv);
        const write = copy === undefined ? writeSystemClipboardText({ dslText: text }, undefined, current) : Promise.resolve().then(() => copy(text)).then(() => true, () => false);
        void write.then(written => { if (current()) setOutcome(written ? "copied" : "copyFailed"); });
      }}>{words.text("copy")}</button>
      <p role="status" className="m-0 px-single">{outcome ? words.text(outcome) : ""}</p>
    </div>
  );
}

export function WorldTerrainMeasurePanel({ terrainJson, store, locale, copy }: { readonly terrainJson: string | undefined; readonly store: TerrainMeasureStore; readonly locale: string; readonly copy?: (text: string) => Promise<void> }) {
  const panel = useRef<HTMLElement>(null);
  const { points, pointer, closed, finished, reference, full } = useSyncExternalStore(store.subscribe, store.get, store.get);
  const grid = useMemo(() => parseTerrainMeasureGrid(terrainJson), [terrainJson]);
  const words = useMemo(() => terrainMeasureWords(locale), [locale]);
  const path = useMemo(() => grid && points.length > 1 ? terrainPath(grid, points, closed, reference) : null, [grid, points, closed, reference]);

  useEffect(() => {
    const keyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey || !store.get().points.length || !editorWindowOwnsEvent(panel.current, event)) return;
      const typing = event.target instanceof Element && event.target.closest(CONTROLS) !== null;
      if (event.key === "Escape") store.clear();
      else if (event.key === "Enter" && !typing) store.finish();
      else if (event.key === "Backspace" && !typing) store.undo();
      else return;
      event.preventDefault();
    };
    window.addEventListener("keydown", keyDown);
    return () => {
      window.removeEventListener("keydown", keyDown);
      store.clear();
    };
  }, [store]);

  const last = points.length - 1;
  return (
    <SharedBorderRow
      as="section"
      ref={panel}
      orientation="vertical"
      data-slot="terrain-measure"
      aria-label={words.text("panel")}
      className="pointer-events-auto relative w-72 max-w-full shrink-0 bg-background text-xs text-foreground"
      onPointerDown={(event) => event.stopPropagation()}
      onPointerMove={(event) => event.stopPropagation()}
      onPointerUp={(event) => event.stopPropagation()}
      onWheel={(event) => event.stopPropagation()}
      onContextMenu={(event) => event.stopPropagation()}
    >
      <SharedBorderRow framed={false} orientation="vertical" data-slot="terrain-measure-body" className="min-h-0 overflow-y-auto overscroll-contain [overflow-wrap:anywhere]">
        {!grid ? <p className="m-0 px-single">{words.text("streamed")}</p> : <>
          <p data-shared-border-cell="" className="m-0 shrink-0 px-single">{words.text(finished ? "done" : last > 0 ? "more" : last === 0 ? "second" : "first")}</p>
          {full ? <p role="alert" className="m-0 shrink-0 px-single">{words.text("full")}</p> : null}
          <label data-shared-border-cell="" className="flex shrink-0 items-center gap-single px-single pointer-coarse:min-h-11">
            <input type="checkbox" checked={closed} onChange={(event) => store.close(event.target.checked)} />
            {words.text("closed")}
          </label>
          {points.length ? <SharedBorderRow framed={false} wrap data-shared-border-cell="">
            <button type="button" data-shared-border-cell="" className={BUTTON} onClick={store.undo}>{words.text("undo")}</button>
            {!finished && last > 0 ? <button type="button" data-shared-border-cell="" className={BUTTON} onClick={store.finish}>{words.text("finish")}</button> : null}
            <button type="button" data-shared-border-cell="" className={BUTTON} onClick={store.clear}>{words.text("clear")}</button>
          </SharedBorderRow> : null}
          {path?.area?.crossing ? <p role="alert" className="m-0 shrink-0 px-single">{words.text("crossing")}</p> : null}
          {closed ? <Reference store={store} words={words} /> : null}
          {path ? <>
            <SharedBorderRow as="dl" framed={false} orientation="vertical" data-shared-border-cell="" className="m-0 shrink-0">
              {words.rows(path).map(([label, value]) => (
                <SharedBorderRow key={label} framed={false} data-shared-border-cell="">
                  <dt data-shared-border-cell="" className="min-w-0 flex-1 px-single">{label}</dt>
                  <dd data-shared-border-cell="" className="m-0 min-w-0 flex-1 px-single text-right">{value}</dd>
                </SharedBorderRow>
              ))}
            </SharedBorderRow>
            {path.profile.length ? <TerrainProfile result={path} words={words} /> : null}
            {path.legs.length > 1 ? <Legs path={path} words={words} /> : null}
            <CopyValues grid={grid} store={store} path={path} words={words} copy={copy} />
          </> : null}
          <div aria-live="polite" data-shared-border-cell={last >= 0 ? "" : undefined} className="shrink-0 px-single">
            {last >= 0 ? <p className="m-0">{words.point(terrainPointName(last), points[last]!, terrainElevationAt(grid, points[last]!))}</p> : null}
          </div>
          {last > 0 ? <details data-shared-border-cell="" className="shrink-0">
            <summary className={SUMMARY}>{words.text("points")}</summary>
            <ol className="m-0 list-none px-single">
              {points.map((point, index) => <li key={index}>{words.point(terrainPointName(index), point, terrainElevationAt(grid, point))}</li>)}
            </ol>
          </details> : null}
          {pointer && !finished ? <p className="m-0 shrink-0 px-single" data-shared-border-cell="" data-slot="terrain-measure-pointer">{words.point(words.text("pointer"), pointer, terrainElevationAt(grid, pointer))}</p> : null}
          <details data-shared-border-cell="" className="shrink-0">
            <summary className={SUMMARY}>{words.text("coordinates")}</summary>
            <Coordinates store={store} words={words} />
          </details>
        </>}
      </SharedBorderRow>
    </SharedBorderRow>
  );
}
