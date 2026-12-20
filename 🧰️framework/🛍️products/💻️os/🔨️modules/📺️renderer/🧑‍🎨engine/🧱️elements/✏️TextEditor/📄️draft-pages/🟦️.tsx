import { useMemo, useState } from "../../⚛️react-port/🟦️.ts";

export const DRAFT_PAGE_UNITS = 16_384;
export interface PagedDraftProps {
  value: string;
  onChange: (value: string) => void;
  readOnly: boolean;
  label: string;
  pageLabel: string;
  previousLabel: string;
  nextLabel: string;
  descriptionId?: string;
  invalid?: boolean;
}

/** 📄️ Splits a whole draft at UTF-16 boundaries without separating a surrogate pair. */
export function draftPageRanges(value: string, maximum = DRAFT_PAGE_UNITS): readonly (readonly [number, number])[] {
  if (!Number.isInteger(maximum) || maximum < 2) throw new RangeError("draft-page.invalid-size");
  const ranges: [number, number][] = [];
  for (let start = 0; start < value.length;) {
    let end = Math.min(start + maximum, value.length);
    if (end < value.length && value.charCodeAt(end - 1) >= 0xd800 && value.charCodeAt(end - 1) <= 0xdbff && value.charCodeAt(end) >= 0xdc00 && value.charCodeAt(end) <= 0xdfff) end--;
    ranges.push([start, end]);
    start = end;
  }
  return ranges.length ? ranges : [[0, 0]];
}

/** ✏️ Replaces only the addressed original page in the complete draft. */
export function replaceDraftPage(value: string, range: readonly [number, number], page: string): string {
  return value.slice(0, range[0]) + page + value.slice(range[1]);
}

/** 📝️ Edits one bounded page while retaining the caller's entire explicit draft. */
export function PagedDraft({ value, onChange, readOnly, label, pageLabel, previousLabel, nextLabel, descriptionId, invalid }: PagedDraftProps) {
  const ranges = useMemo(() => draftPageRanges(value), [value]);
  const [selected, setSelected] = useState(0);
  const page = Math.min(selected, ranges.length - 1);
  const [start, end] = ranges[page]!;
  const text = value.slice(start, end);
  const replace = (next: string) => onChange(replaceDraftPage(value, [start, end], next));
  return <div className="flex min-h-0 flex-1 flex-col">
    <div className="flex shrink-0 items-center gap-2">
      <button type="button" aria-label={previousLabel} disabled={page === 0} onClick={() => setSelected(page - 1)}>‹</button>
      <label>{pageLabel} <select aria-label={pageLabel} value={page} onChange={(event) => setSelected(Number(event.currentTarget.value))}>
        {ranges.map((_, index) => <option key={index} value={index}>{index + 1} / {ranges.length}</option>)}
      </select></label>
      <button type="button" aria-label={nextLabel} disabled={page + 1 === ranges.length} onClick={() => setSelected(page + 1)}>›</button>
    </div>
    <textarea className="min-h-0 w-full flex-1 resize-none bg-transparent font-mono text-xs text-foreground" wrap="off" style={{ fieldSizing: "fixed" }} value={text} readOnly={readOnly} spellCheck={false} autoCorrect="off" autoCapitalize="off" aria-label={label} aria-describedby={descriptionId} aria-invalid={invalid || undefined}
      onChange={(event) => { if (!readOnly) replace(event.currentTarget.value); }}
      onPaste={(event) => { if (readOnly) return; const pasted = event.clipboardData.getData("text/plain"); if (pasted.length <= DRAFT_PAGE_UNITS) return; event.preventDefault(); const target = event.currentTarget; replace(text.slice(0, target.selectionStart) + pasted + text.slice(target.selectionEnd)); }} />
  </div>;
}
