/** 🎚️ Stages the current number-entry keyboard contract in the pinned Pages shell. */
import { homedir } from "node:os";
import { join } from "node:path";

const file = Bun.file(join(homedir(), ".rb/pg/🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪜️Stepper/🟦️.tsx"));
const source = await file.text();
const editKeys = `          } else if (e.key === "Escape") {
            setRefusal(null);
            setDraft(null);
            if (isEditing) {
              setIsEditing(false);
              setInternalValue(value ?? defaultValue);
              (e.target as HTMLInputElement).blur();
            }
          } else if (e.key === "Enter") {
            if (isEditing) {
              setIsEditing(false);
              (e.target as HTMLInputElement).blur();
            }
          }`;
const edits = [
  ["  onPointerCancel?: () => void;", "  onPointerCancel?: () => void;\n  onEditCancel?: () => void;"],
  ["onPointerUp, onPointerCancel, interactionId,", "onPointerUp, onPointerCancel, onEditCancel, interactionId,"],
  ["  const handleMouseUp = () => {", `  const handleKeyboardStep = (increment: number) => (event: React.MouseEvent<HTMLButtonElement>) => {
    if (event.detail !== 0 || disabled) return;
    setHasBeenEdited(true);
    setDraft(null);
    setRefusal(null);
    onPointerDown?.();
    applyDelta(increment);
    onPointerUp?.();
  };

  const handleMouseUp = () => {`],
  ['        onMouseDown={handleMouseDown(-step)}', '        onClick={handleKeyboardStep(-step)}\n        onMouseDown={handleMouseDown(-step)}'],
  ['        onMouseDown={handleMouseDown(step)}', '        onClick={handleKeyboardStep(step)}\n        onMouseDown={handleMouseDown(step)}'],
  [editKeys, `          } else if ((e.key === "Escape" || e.key === "Enter") && isEditing) {
            e.preventDefault();
            e.stopPropagation();
            const cancel = e.key === "Escape";
            if (!cancel && refusal) return;
            if (cancel) {
              setRefusal(null);
              setDraft(null);
              setInternalValue(value ?? defaultValue);
              onEditCancel?.();
            }
            e.currentTarget.blur();
          }`],
];
let next = source;
for (const [before, after] of edits) {
  if (next.includes(after)) continue;
  if (next.split(before).length !== 2) throw Error(`Pinned Stepper anchor changed: ${before.split("\n")[0]}`);
  next = next.replace(before, after);
}
await Bun.write(file, next);
