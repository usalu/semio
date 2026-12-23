/** 🖼️ The displays of the visible nodes: a small table, plot, picture, tree or text under each.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | displays}.
 */

import * as React from "../../../⚛️react-port/🟦️.ts";
import { type AppCatalogue } from "@semio-tech/framework";
import { boxIndex, nodeBoxes, type Camera, type Size } from "../../🗒️annotations/🟦️.ts";
import { catalogueText } from "../../🧩️extension-texts/🟦️.ts";
import LABELS from "../🗣️labels/🔣️.json";
import { catalogueDisplays, displayContent, displayPlaces, displayValues, type DisplayContent } from "../🟦️.ts";

type SceneNode = { readonly id: string; readonly x: number; readonly y: number; readonly width: number; readonly height: number; readonly label?: string };

export function displayLabel(key: keyof typeof LABELS, language: string): string {
  return catalogueText(LABELS[key], language);
}

function summary(content: DisplayContent, language: string): string {
  if (content.kind === "text") return content.text;
  if (content.kind === "color") return content.color;
  if (content.kind === "image") return displayLabel("picture", language);
  return `${content.total} ${displayLabel("items", language)}`;
}

function Body({ content, language }: { readonly content: DisplayContent; readonly language: string }) {
  const rest = (shown: number, total: number) => (total > shown ? <div className="text-muted-foreground">{`+${total - shown} ${displayLabel("more", language)}`}</div> : null);
  if (content.kind === "text") return <div className="break-words">{content.text}</div>;
  if (content.kind === "color") return <div className="flex items-center gap-1"><span className="h-4 w-4 rounded-sm border" style={{ background: content.color }} />{content.color}</div>;
  if (content.kind === "image") return <img className="max-h-full max-w-full object-contain" src={content.src} alt={displayLabel("picture", language)} />;
  if (content.kind === "tree")
    return (
      <>
        <ul>{content.lines.map((line, at) => <li key={at} className="truncate" style={{ paddingLeft: line.depth * 8 }}>{line.text}</li>)}</ul>
        {rest(content.lines.filter((line) => line.depth === 0).length, content.total)}
      </>
    );
  if (content.kind === "chart") {
    const span = content.high - content.low || 1;
    const path = content.points.map((point, at) => `${content.points.length > 1 ? (at / (content.points.length - 1)) * 100 : 50},${38 - ((point - content.low) / span) * 36}`).join(" ");
    return (
      <>
        <svg role="img" aria-label={`${displayLabel("plot", language)} ${content.total} ${displayLabel("items", language)}: ${content.low} – ${content.high}`} viewBox="0 0 100 40" preserveAspectRatio="none" className="h-24 w-full">
          <polyline points={path} fill="none" stroke="currentColor" strokeWidth={1.5} vectorEffect="non-scaling-stroke" />
        </svg>
        <div className="flex justify-between text-muted-foreground"><span>{content.low}</span><span>{content.high}</span></div>
      </>
    );
  }
  return (
    <>
      <table className="w-full table-fixed">
        <thead className="sr-only"><tr><th>{displayLabel("key", language)}</th><th colSpan={Math.max(1, ...content.rows.map((row) => row[1].length))}>{displayLabel("value", language)}</th></tr></thead>
        <tbody>
          {content.rows.map(([key, cells]) => (
            <tr key={key}>
              <th scope="row" className="truncate text-left font-normal text-muted-foreground">{key}</th>
              {cells.map((cell, at) => <td key={at} className="truncate">{cell}</td>)}
            </tr>
          ))}
        </tbody>
      </table>
      {rest(content.rows.length, content.total)}
    </>
  );
}

export function DisplayLayer({ catalogue, nodes, hostSnapshotJson, evalJson, camera, size, language }: {
  readonly catalogue: AppCatalogue | undefined;
  readonly nodes: readonly SceneNode[];
  readonly hostSnapshotJson: string | null | undefined;
  readonly evalJson: string | null | undefined;
  readonly camera: Camera;
  readonly size: Size;
  readonly language: string;
}) {
  const boxes = React.useMemo(() => nodeBoxes(nodes), [nodes]);
  const near = React.useMemo(() => boxIndex(boxes), [boxes]);
  const values = React.useMemo(() => displayValues(catalogueDisplays(catalogue), hostSnapshotJson, evalJson), [catalogue, hostSnapshotJson, evalJson]);
  const wanted = React.useMemo(() => new Map([...values].map(([id, entry]) => [id, entry.port])), [values]);
  const cache = React.useMemo(() => new Map<string, DisplayContent>(), [values]);
  const names = React.useMemo(() => new Map(nodes.map((node) => [node.id, node.label || node.id])), [nodes]);
  return (
    <div className="pointer-events-none absolute inset-0 overflow-hidden">
      {displayPlaces(wanted, boxes, near, camera, size).map(({ nodeId, port, level, rect }) => {
        const entry = values.get(nodeId)!;
        const content = cache.get(nodeId) ?? cache.set(nodeId, displayContent(entry.display.kind, entry.value)).get(nodeId)!;
        return (
          <section key={nodeId} aria-label={`${names.get(nodeId)} · ${port}`} data-graph-display={nodeId} data-display-kind={content.kind} data-display-level={level}
            className="absolute overflow-hidden rounded-md border bg-background px-1 text-[11px] leading-4 text-foreground" style={{ left: rect.left, top: rect.top, width: rect.width, maxHeight: rect.height }}>
            {level === "chip" ? <div className="truncate">{summary(content, language)}</div> : <Body content={content} language={language} />}
          </section>
        );
      })}
    </div>
  );
}
