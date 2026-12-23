/** 🖱️ The in-place editors themselves: one reachable button on each published port row, and the control it opens.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | the operator inputs}.
 */

import { useState } from "../../../⚛️react-port/🟦️.ts";
import { OPERATOR_INPUT_FILE_LIMIT, operatorInputPress, operatorInputValue, type OperatorInputEditor, type OperatorInputValue } from "../🟦️.ts";

export type OperatorInputLabels = { readonly edit: string; readonly reset: string; readonly apply: string; readonly tooLarge: string };

export function OperatorInputEditors({ editors, labels, onSet }: { readonly editors: readonly OperatorInputEditor[]; readonly labels: OperatorInputLabels; readonly onSet: (nodeId: string, port: string, value: OperatorInputValue | null) => void }) {
  const [openKey, setOpenKey] = useState<string | null>(null);
  return (
    <div className="pointer-events-none absolute inset-0 z-45" onKeyDown={(event) => event.stopPropagation()}>
      {editors.map((editor) => {
        const name = labels.edit.replace("{{name}}", editor.name);
        const shown = editor.choices.find((choice) => choice.value === editor.value)?.label ?? (editor.value === null || editor.kind === "file" ? "" : String(editor.value));
        const press = () => {
          const value = operatorInputPress(editor);
          if (value === null) setOpenKey(openKey === editor.key ? null : editor.key);
          else onSet(editor.nodeId, editor.port, value);
        };
        const close = (value?: OperatorInputValue | null) => {
          setOpenKey(null);
          if (value !== undefined && value !== editor.value) onSet(editor.nodeId, editor.port, value);
        };
        return (
          <div key={editor.key} className="pointer-events-auto absolute" style={{ left: editor.left, top: editor.top }} onPointerDown={(event) => event.stopPropagation()} onDoubleClick={(event) => event.stopPropagation()}>
            <button
              type="button"
              className="block cursor-pointer rounded border border-transparent bg-transparent p-0 hover:border-accent focus-visible:border-accent"
              style={{ width: editor.width, height: editor.height }}
              data-graph-input={editor.key}
              aria-label={shown ? `${name}: ${shown}` : name}
              title={shown ? `${editor.name}: ${shown}` : editor.name}
              {...(editor.kind === "toggle" ? { role: "switch", "aria-checked": editor.value === true } : {})}
              {...(editor.kind === "toggle" || editor.kind === "button" ? {} : { "aria-expanded": openKey === editor.key })}
              onClick={press}
            />
            {openKey === editor.key ? <OperatorInputControl editor={editor} name={name} labels={labels} onClose={close} /> : null}
          </div>
        );
      })}
    </div>
  );
}

function OperatorInputControl({ editor, name, labels, onClose }: { readonly editor: OperatorInputEditor; readonly name: string; readonly labels: OperatorInputLabels; readonly onClose: (value?: OperatorInputValue | null) => void }) {
  const [text, setText] = useState(editor.value === null || editor.kind === "file" ? "" : String(editor.value));
  const [refusal, setRefusal] = useState(false);
  const commit = (next: string) => {
    const value = operatorInputValue(editor, next);
    if (value === undefined) setRefusal(true);
    else onClose(value);
  };
  const read = (file: File | undefined) => {
    if (!file) return;
    if (file.size > OPERATOR_INPUT_FILE_LIMIT) return setRefusal(true);
    const reader = new FileReader();
    reader.onload = () => onClose(String(reader.result));
    reader.onerror = () => setRefusal(true);
    reader.readAsDataURL(file);
  };
  const common = { autoFocus: true, "aria-label": name, "aria-invalid": refusal, className: "w-44 rounded border border-border bg-background px-1 text-sm text-foreground" };
  return (
    <form
      className="absolute left-0 top-full z-50 mt-1 flex items-center gap-1 rounded border border-accent bg-background p-1"
      onSubmit={(event) => {
        event.preventDefault();
        if (editor.kind !== "file") commit(text);
      }}
      onKeyDown={(event) => {
        if (event.key !== "Escape") return;
        event.preventDefault();
        onClose();
      }}
    >
      {editor.kind === "choice" ? (
        <select {...common} value={text} onChange={(event) => commit(event.currentTarget.value)}>
          {editor.value === null ? <option value="" /> : null}
          {editor.choices.map((choice) => (
            <option key={choice.value} value={choice.value}>
              {choice.label}
            </option>
          ))}
        </select>
      ) : editor.kind === "file" ? (
        <input {...common} type="file" accept={editor.accept.join(",")} onChange={(event) => read(event.currentTarget.files?.[0])} />
      ) : (
        <input
          {...common}
          type={editor.kind === "slider" ? "range" : editor.kind === "color" || editor.kind === "date" ? editor.kind : "text"}
          inputMode={editor.kind === "number" ? "decimal" : undefined}
          min={editor.min}
          max={editor.max}
          step={editor.step}
          value={text}
          onChange={(event) => {
            setText(event.currentTarget.value);
            setRefusal(false);
          }}
        />
      )}
      {editor.kind === "slider" ? <output className="text-sm tabular-nums">{text}</output> : null}
      {editor.kind === "choice" || editor.kind === "file" ? null : (
        <button type="submit" className="rounded border border-border px-1 text-sm">
          {labels.apply}
        </button>
      )}
      <button type="button" className="rounded border border-border px-1 text-sm" onClick={() => onClose(null)}>
        {labels.reset}
      </button>
      {refusal && editor.kind === "file" ? (
        <span role="alert" className="text-xs text-destructive">
          {labels.tooLarge}
        </span>
      ) : null}
    </form>
  );
}
