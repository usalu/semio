/** 📈️ The elevation profile over the whole measured line: a chart read by pointer and finger, and the same values as a table. */
import { useId, useState } from "../../../../⚛️react-port/🟦️.ts";
import { terrainProfileElevation } from "../../🟦️.ts";
import type { TerrainPath } from "../../🛤️path/🟦️.ts";
import type { TerrainMeasureWords } from "../🗣️words/🟦️.ts";

const TABLE_STEPS = 10;
const WIDTH = 256;
const HEIGHT = 96;

export function TerrainProfile({ result, words }: { readonly result: TerrainPath; readonly words: TerrainMeasureWords }) {
  const id = useId();
  const [cursor, setCursor] = useState<number | null>(null);
  const low = result.minimum ?? 0;
  const span = Math.max((result.maximum ?? 0) - low, 1);
  const x = (distance: number) => result.distance > 0 ? distance / result.distance * WIDTH : 0;
  const y = (elevation: number) => HEIGHT - 4 - (elevation - low) / span * (HEIGHT - 8);
  const path = result.profile.map(([a, from, b, to], index) => `${index && Math.abs(result.profile[index - 1]![2] - a) < 1e-6 ? "L" : "M"}${x(a)} ${y(from)}L${x(b)} ${y(to)}`).join("");
  const hovered = cursor === null ? null : terrainProfileElevation(result.profile, cursor);
  const scrub = (event: { readonly currentTarget: Element; readonly clientX: number }) => {
    const box = event.currentTarget.getBoundingClientRect();
    if (box.width > 0) setCursor(Math.min(Math.max((event.clientX - box.left) / box.width, 0), 1) * result.distance);
  };
  const samples = Array.from({ length: TABLE_STEPS + 1 }, (_, step) => result.distance * step / TABLE_STEPS);
  return (
    <figure data-shared-border-cell="" className="m-0 min-w-0 shrink-0 px-single">
      <figcaption className="font-medium">{words.text("profile")}</figcaption>
      <span>{words.metres(result.maximum)}</span>
      <svg
        role="img"
        aria-labelledby={`${id}-title ${id}-summary`}
        viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
        preserveAspectRatio="none"
        className="block h-24 shrink-0 w-full touch-pan-y border-b border-l border-border"
        onPointerDown={scrub}
        onPointerMove={scrub}
        onPointerLeave={(event) => { if (event.pointerType !== "touch") setCursor(null); }}
      >
        <title id={`${id}-title`}>{words.text("profile")}</title>
        <desc id={`${id}-summary`}>{words.summary(result)}</desc>
        <path d={path} fill="none" stroke="currentColor" strokeWidth="2" vectorEffect="non-scaling-stroke" />
        {cursor === null ? null : <line x1={x(cursor)} x2={x(cursor)} y1="0" y2={HEIGHT} stroke="currentColor" strokeOpacity="0.5" vectorEffect="non-scaling-stroke" />}
      </svg>
      <div className="flex flex-wrap justify-between">
        <span>{words.metres(result.minimum)}</span>
        <span aria-hidden="true">{cursor === null ? words.metres(result.distance) : `${words.metres(cursor)}: ${words.metres(hovered)}`}</span>
      </div>
      <details>
        <summary className="cursor-pointer px-single py-1 pointer-coarse:py-3">{words.text("table")}</summary>
        <table className="w-full">
          <thead><tr><th scope="col" className="text-left">{words.text("along")}</th><th scope="col" className="text-right">{words.text("elevation")}</th></tr></thead>
          <tbody>
            {samples.map((distance, step) => <tr key={step}><td>{words.metres(distance)}</td><td className="text-right">{words.metres(terrainProfileElevation(result.profile, distance))}</td></tr>)}
          </tbody>
        </table>
      </details>
    </figure>
  );
}
