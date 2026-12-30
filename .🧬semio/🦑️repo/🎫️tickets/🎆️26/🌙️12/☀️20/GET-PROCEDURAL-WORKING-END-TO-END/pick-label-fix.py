#!/usr/bin/env python3
"""🏷️ A pick target without a label (the flow board names none for nodes and wires) is ordered and listed by its id, and a fault of the
pick list stays inside the list. `pick-label-fix.py <tree>...` (no argument: release27, import27, live)."""
import json, sys
from pathlib import Path

HOME = Path.home()
TREES = [HOME / ".l/3f08/release27", HOME / ".l/3f08/import27", HOME / "Documents/semio"]
UI = "🧰️framework/🔨️modules/🖱️ui"
SORT = f"{UI}/🔨️modules/🎯️canvas-pick-targets/🟦️.ts"
MENU = f"{UI}/🎯️targets/⚛️react/📋️canvas-pick/🟦️.tsx"
TYPES = "🧰️framework/🔨️modules/🛂️manifest/🏷️ui-contract-and-canvas-types/🟦️.ts"
LAW = f"{UI}/🎯️targets/⚛️react/📋️canvas-pick/🧪️tests/🏷️unlabelled-targets/🟦️.test.tsx"
CASES = f"{UI}/🎯️targets/⚛️react/📋️canvas-pick/🧪️tests/🧫️fixtures/unlabelled-pick.json"


def swap(text, old, new, label):
    if new in text:
        return text
    if text.count(old) != 1:
        sys.exit(f"anchor {label}: found {text.count(old)} times")
    return text.replace(old, new, 1)


def sort(text):
    return swap(text, "left.label.localeCompare(right.label)", "(left.label ?? left.id).localeCompare(right.label ?? right.id)", "sort")


def types(text):
    head = text.index("export type CanvasPickTarget = {")
    end = text.index("};", head)
    block = swap(text[head:end], "  readonly label: string;\n", "  readonly label?: string;\n", "type")
    return text[:head] + block + text[end:]


def menu(text):
    if "CanvasPickMenuBoundary" in text:
        return text
    text = swap(text, "/** 🎯️ Fixed DOM pick list for overlapping canvas targets (not painted on the infinite canvas). */\nexport function CanvasPickMenu({", """/** 🧯️ Keeps a fault of the pick list inside the list: it is logged and the pick dismissed, the surface around it and its session stay. */
class CanvasPickMenuBoundary extends React.Component<{ readonly onDismiss: () => void; readonly children: React.ReactNode }, { readonly failed: boolean }> {
  override state = { failed: false };
  static getDerivedStateFromError(): { readonly failed: boolean } {
    return { failed: true };
  }
  override componentDidCatch(error: unknown): void {
    console.error("[canvas-pick] the pick list failed", error);
    this.props.onDismiss();
  }
  override render(): React.ReactNode {
    return this.state.failed ? null : this.props.children;
  }
}

/** 🎯️ Fixed DOM pick list for overlapping canvas targets (not painted on the infinite canvas). */
export function CanvasPickMenu(props: CanvasPickMenuProps): React.ReactNode {
  return (
    <CanvasPickMenuBoundary key={props.request?.targets.map(canvasPickTargetKey).join(" ") ?? ""} onDismiss={props.onDismiss}>
      <CanvasPickList {...props} />
    </CanvasPickMenuBoundary>
  );
}

function CanvasPickList({""", "menu")
    return text


FIXTURE = {
    "document": "a restored flow holding an added, unwired widget over another one: the board names neither node",
    "targets": [
        {"id": "outline", "domain": "node", "generality": 1},
        {"id": "added-rect", "domain": "node", "generality": 1},
        {"id": "Width · number", "domain": "handle", "generality": 2, "label": "Width · number"},
        {"id": "canvas", "domain": "group", "generality": 0},
    ],
    "listed": ["group canvas", "node added-rect", "node outline", "handle Width · number"],
}

LAW_TEXT = '''/** 🏷️ LAW: targets without a label are listed by their id, and a fault of the list dismisses it without taking its surface down.
 * Corpus `../🧫️fixtures/unlabelled-pick.json`. */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { CanvasPickMenu } from "../../🟦️.tsx";
import law from "../🧫️fixtures/unlabelled-pick.json";

const request = { client: { x: 10, y: 10 }, targets: law.targets } as never;
const quiet = () => {};

afterEach(cleanup);

test("unlabelled targets are ordered and listed by their id", () => {
  render(<CanvasPickMenu request={request} hoveredKey={null} onHoverKey={quiet} onPick={quiet} onDismiss={quiet} title={"Pick" as never} />);
  expect(screen.getAllByRole("menuitem").map((item) => item.textContent)).toEqual(law.listed);
});

test("a fault of the list leaves the surface around it standing", () => {
  const dismissed = vi.fn(), logged = vi.spyOn(console, "error").mockImplementation(quiet);
  render(
    <div>
      <span>graph</span>
      <CanvasPickMenu request={request} hoveredKey={null} onHoverKey={quiet} onPick={quiet} onDismiss={dismissed} title={"Pick" as never} renderRow={() => { throw new Error("row"); }} />
    </div>,
  );
  expect(screen.getByText("graph")).toBeTruthy();
  expect(dismissed).toHaveBeenCalled();
  expect(screen.queryByRole("menu")).toBeNull();
  logged.mockRestore();
});
'''


def main():
    for tree in [Path(a) for a in sys.argv[1:]] or TREES:
        if str(tree).startswith(str(HOME / ".l/3f08/c")):
            sys.exit("sealed captures are read only")
        outputs = {path: edit((tree / path).read_text()) for path, edit in ((SORT, sort), (MENU, menu), (TYPES, types))}
        outputs[LAW] = LAW_TEXT
        outputs[CASES] = json.dumps(FIXTURE, indent=2, ensure_ascii=False) + "\n"
        for path, text in outputs.items():
            target = tree / path
            if not (target.exists() and target.read_text() == text):
                print(f"{tree.name}: wrote {path.split('🔨️modules/', 1)[1]}")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text)


main()
