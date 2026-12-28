/** 🏞️ Same-origin first frames and the scale metadata used by live friezes. */
import type { ReactElement } from "react";
import type { CategoryId } from "@teaching/staffage";
import type { PreviewSpan } from "../../⚙️config/🟦️.ts";

const sheet = `${import.meta.env.BASE_URL}staffage-overview.svg`;
const phoneSheet = `${import.meta.env.BASE_URL}staffage-overview-phone.svg`;
let metadata: { readonly element: HTMLElement; readonly spans: Readonly<Record<string, PreviewSpan[]>> } | undefined;

/** 📐️ The authored placement spans of one desktop still. */
export function stillSpans(id: string): PreviewSpan[] | null {
  if (typeof document === "undefined") return null;
  const element = document.getElementById("staffage-still-spans");
  if (!element?.textContent) return null;
  if (metadata?.element !== element) metadata = { element, spans: JSON.parse(element.textContent) as Readonly<Record<string, PreviewSpan[]>> };
  return metadata.spans[id] ?? null;
}

/** 🎨️ A single figure symbol for a live desktop frieze. */
export function overviewInk(viewpoint: string, asset: string): string {
  return `${sheet}#staffage-ink-${viewpoint}-${asset}`;
}

/** 🖼️ A still stays in place until the drawing worker has painted a figure. */
export function Still({ id, label, phone }: { readonly id: CategoryId | "hero"; readonly label?: string; readonly phone?: boolean }): ReactElement {
  return <svg data-still={id} role={label ? "img" : undefined} aria-label={label} aria-hidden={!label} className="pointer-events-none h-full w-full text-foreground"><use href={`${phone ? phoneSheet : sheet}#staffage-still-${id}`} /></svg>;
}
