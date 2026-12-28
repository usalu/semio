/** 🪟️ InkCanvasHost overlays: the selection chrome with its resize handles, the viewport grid and the text and table cell editor overlays. */
import { useEffect, useId, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { Input, SharedBorderRow, useLabel } from "@semio-tech/ui-react";
import type { InkBounds, InkTableItem, InkTextItem, InkTextParagraph } from "../🧾️ink-model/🟦️.ts";
import { inkHtmlToParagraphs, inkParagraphsToHtml } from "../🌳️ink-document-ops/🟦️.ts";

//#region 🔖️InkCanvasHost
//#region Overlays
export function InkTextEditorOverlay({ block, screenBounds, onCommit, onCancel }: { readonly block: InkTextItem; readonly screenBounds: InkBounds; readonly onCommit: (paragraphs: readonly InkTextParagraph[]) => void; readonly onCancel: () => void }) {
  const editorRef = useRef<HTMLDivElement | null>(null);
  const selection = useRef<Range | null>(null);
  const finished = useRef(false);
  const [linkOpen, setLinkOpen] = useState(false);
  const linkRef = useRef<HTMLInputElement | null>(null);
  const [html] = useState(() => inkParagraphsToHtml(block.paragraphs));
  const editorLabel = useLabel("ui.ink.editText");
  const linkLabel = useLabel("ui.ink.link");
  const linkPrompt = useLabel("ui.ink.linkUrlPrompt");
  const insertLabel = useLabel("ui.ink.insertLink");
  const cancelLabel = useLabel("ui.common.cancel");
  const formats = [
    { id: "bold", label: useLabel("ui.ink.bold"), text: "B", style: "font-bold" },
    { id: "italic", label: useLabel("ui.ink.italic"), text: "I", style: "italic" },
    { id: "underline", label: useLabel("ui.ink.underline"), text: "U", style: "underline" },
  ];
  const focusEditor = () => {
    const editor = editorRef.current;
    if (!editor) return;
    editor.focus();
    const range = selection.current;
    const active = editor.ownerDocument.getSelection();
    if (range && active && editor.contains(range.commonAncestorContainer)) {
      active.removeAllRanges();
      active.addRange(range);
    }
    selection.current = null;
  };
  const apply = (command: string, value?: string) => {
    focusEditor();
    editorRef.current?.ownerDocument.execCommand(command, false, value);
  };
  const closeLink = () => {
    focusEditor();
    setLinkOpen(false);
  };
  const insertLink = () => {
    const url = linkRef.current?.value.trim();
    if (url) apply("createLink", url);
    closeLink();
  };
  useEffect(() => {
    const editor = editorRef.current;
    if (!editor) return;
    const range = editor.ownerDocument.createRange();
    range.selectNodeContents(editor);
    selection.current = range;
    focusEditor();
  }, []);
  const button = "min-h-6 min-w-6 max-w-full px-single py-1 text-xs hover:bg-muted focus-visible:outline-2 focus-visible:-outline-offset-2 pointer-coarse:min-h-[44px] pointer-coarse:min-w-[44px] [overflow-wrap:anywhere]";
  return (
    <SharedBorderRow
      data-ink-editor-overlay="" role="dialog" aria-label={editorLabel} orientation="vertical" overlay="chip" className="absolute z-30 min-h-0 max-w-full"
      style={{ left: screenBounds.x, top: screenBounds.y, width: screenBounds.width, height: screenBounds.height }}
      onKeyDown={event => {
        if (event.key !== "Escape" || event.nativeEvent.isComposing || finished.current) return;
        event.preventDefault();
        event.stopPropagation();
        if (linkOpen) return closeLink();
        finished.current = true;
        onCancel();
      }}
      onBlur={event => {
        const editor = editorRef.current;
        if (finished.current || !editor) return;
        if (event.currentTarget.contains(event.relatedTarget)) {
          const active = editor.ownerDocument.getSelection();
          if (event.target === editor && active?.rangeCount && editor.contains(active.anchorNode)) selection.current = active.getRangeAt(0).cloneRange();
          return;
        }
        finished.current = true;
        onCommit(inkHtmlToParagraphs(editor));
      }}
    >
      <SharedBorderRow framed={false} data-shared-border-cell="" wrap className="max-h-[50%] shrink-0 overflow-y-auto overscroll-contain">
        {formats.map(format => (
          <button key={format.id} type="button" aria-label={format.label} title={format.label} data-shared-border-cell="" className={`${button} ${format.style}`} onMouseDown={event => event.preventDefault()} onClick={() => apply(format.id)}>
            {format.text}
          </button>
        ))}
        <button type="button" aria-expanded={linkOpen} data-shared-border-cell="" className={button} onClick={() => linkOpen ? closeLink() : setLinkOpen(true)}>{linkLabel}</button>
        {linkOpen ? <>
          <input ref={linkRef} autoFocus data-shared-border-cell="" type="url" aria-label={linkPrompt} placeholder={linkPrompt} className="min-w-0 max-w-full px-single text-sm" onKeyDown={event => {
            if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
            event.preventDefault();
            event.stopPropagation();
            insertLink();
          }} />
          <button type="button" data-shared-border-cell="" className={button} onClick={insertLink}>{insertLabel}</button>
          <button type="button" data-shared-border-cell="" className={button} onClick={closeLink}>{cancelLabel}</button>
        </> : null}
      </SharedBorderRow>
      <div
        ref={editorRef} role="textbox" aria-multiline="true" aria-label={editorLabel}
        contentEditable suppressContentEditableWarning
        data-shared-border-cell="" className="text-foreground bg-transparent min-h-0 w-full flex-1 overflow-auto overscroll-contain p-single focus-visible:outline-2 focus-visible:-outline-offset-2"
        style={{ fontSize: block.fontSize, fontWeight: block.fontWeight, textAlign: block.align }}
        dangerouslySetInnerHTML={{ __html: html }}
      />
    </SharedBorderRow>
  );
}

export function InkTableCellEditorOverlay({
  block,
  row,
  col,
  screenBounds,
  onCommit,
  onCancel,
}: {
  readonly block: InkTableItem;
  readonly row: number;
  readonly col: number;
  readonly screenBounds: InkBounds;
  readonly onCommit: (content: string, advance?: boolean) => void;
  readonly onCancel: () => void;
}) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const id = useId();
  const label = useLabel("ui.ink.editCell");
  const finished = useRef(false);
  const finish = (value: string, key?: string) => {
    if (finished.current) return;
    finished.current = true;
    if (key === "Escape") onCancel();
    else if (key) onCommit(value, true);
    else onCommit(value);
  };
  useEffect(() => {
    inputRef.current?.focus();
    inputRef.current?.select();
  }, []);
  return (
    <SharedBorderRow overlay="chip" data-ink-editor-overlay="" className="absolute z-30" style={{ left: screenBounds.x, top: screenBounds.y, width: screenBounds.width, height: screenBounds.height }}>
      <Input
        id={`ink-table-cell-${id}`}
        aria-label={label}
        ref={inputRef}
        className="min-w-0 flex-1 text-sm"
        defaultValue={block.rows[row]?.[col]?.content ?? ""}
        onKeyDown={event => {
          if (event.nativeEvent.isComposing || !["Escape", "Enter", "Tab"].includes(event.key)) return;
          event.preventDefault();
          event.stopPropagation();
          finish(event.currentTarget.value, event.key);
        }}
        onBlur={event => finish(event.currentTarget.value)}
      />
    </SharedBorderRow>
  );
}
//#endregion Overlays
//#endregion 🔖️InkCanvasHost
