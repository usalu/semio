/** ⌨️ The two window-scope decisions as laws over ONE language-neutral fixture
 * (`🏛️ShellHost/🧫️fixtures/⌨️window-scope/🔣️.json`), shared verbatim with the wgpu shell's Rust twin
 * (`🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🦀️.rs`).
 *
 * 🏁️ What these encode: at boot and after every mode switch the React shell left `activeWindowId` at
 * `null`, and its keybinding loop resolved a chord against the FOCUSED window kind alone. Measured on
 * `http://127.0.0.1:6018/?plugin=generation3d`: `mod+shift+g` (Add Generation) invoked NOTHING with the
 * app untouched (no active window at all), and still nothing once `procedural-main` was active (the
 * flow window does not own the verb) — while `addGeneration` is declared on the Generations window and
 * the chord is app-wide (`✏️editor/🦀️.rs`). Two layers, two laws:
 *   1. a seeded mode layout ALWAYS opens with one window active ({@link dockSeedActiveWindowIdV1});
 *   2. an app-wide chord addresses the window of the ACTIVE MODE that owns the verb, focused or not,
 *      and is a hinted no-op — never a dead key — when no mounted window owns it
 *      ({@link resolveKeybindingTargetWindowV1}).
 *
 * ⚖️ Every row runs at least twice: through the shipped module and through an independent in-file
 * oracle. */

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, it } from "vitest";
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { SHELL_KEYBINDINGS } from "@semio-tech/ui-react";
import { decodeWorldProjectionTemplateId, worldProjectionSpecIconId } from "@semio-tech/infinite-world-r3f";
import { TOOL_RUN_STEP_CHORD } from "@semio-tech/framework-tool-run-ts/actions";
import { keyboardEventMatchesChord } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import {
  KEYBINDING_UNOWNED_LABEL,
  chordCarriesAcceleratorV1,
  dockSeedActiveWindowIdV1,
  keybindingUnownedTextV1,
  modeLayoutStacksV1,
  appClaimedShellChordsV1, reservedShellChordsV1,
  resolveKeybindingTargetWindowV1,
  type WindowScopeInstanceV1,
  type WindowScopeKindV1,
  type WindowScopeStackV1,
} from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts";

type FixtureApp = { readonly kinds: readonly WindowScopeKindV1[]; readonly modes: Readonly<Record<string, WindowLayoutNode>> };
type Fixture = {
  readonly note: string;
  readonly apps: Readonly<Record<string, FixtureApp>>;
  readonly stacks: readonly { readonly id: string; readonly app: string; readonly mode: string; readonly expected: readonly WindowScopeStackV1[] }[];
  readonly dockSeed: readonly { readonly id: string; readonly app: string; readonly mode: string; readonly activeWindowId: string | null; readonly expected: string | null }[];
  readonly tabPresentation: readonly { readonly id: string; readonly kindIconId: string; readonly templateId: string | null; readonly expectedIconId: string }[];
  readonly chords: readonly { readonly id: string; readonly app: string; readonly mode: string; readonly focusedWindowId: string | null; readonly actionId: string; readonly expectedKind: string; readonly expectedWindowId: string | null }[];
  readonly unownedHint: readonly { readonly locale: string; readonly chord: string; readonly label: string; readonly text: string }[];
  readonly claimedChords: {
    readonly shellTable: Readonly<Record<string, string>>;
    readonly cases: readonly { readonly id: string; readonly keys: readonly string[]; readonly overrides: Readonly<Record<string, string>>; readonly claimed: readonly (readonly [string, string])[]; readonly reserved: readonly string[] }[];
  };
  readonly reservedChords: {
    readonly note: string;
    readonly collision: { readonly shellControlId: string; readonly chord: string; readonly alsoMintedFor: string };
    readonly shellTable: Readonly<Record<string, string>>;
    readonly overrides: Readonly<Record<string, string>>;
    readonly expected: readonly string[];
    readonly cases: readonly { readonly chord: string; readonly accelerator: boolean; readonly reserved: boolean; readonly why?: string }[];
  };
};

const fixturePath = resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️window-scope/🔣️.json");
const fixture = JSON.parse(readFileSync(fixturePath, "utf8")) as Fixture;


const appOf = (id: string): FixtureApp => fixture.apps[id]!;
const layoutOf = (app: string, mode: string): WindowLayoutNode => appOf(app).modes[mode]!;
/** 🪟️ The active mode's live instances in layout order — instance id == kind id for every fixture app. */
const mountedOf = (app: string, mode: string): readonly WindowScopeInstanceV1[] =>
  modeLayoutStacksV1(layoutOf(app, mode)).flatMap((stack) => stack.windowIds.map((id) => ({ id, windowKindId: id })));

/** ⚖️ An independent walk of the same layout: collects window ids depth-first with a plain recursion
 * and picks the first stack's shown tab, written without reusing the shipped helpers. */
function oracleStacks(node: WindowLayoutNode): { windowIds: string[]; activeWindowId: string | null }[] {
  if (node.kind === "window") return [{ windowIds: [node.windowKindId], activeWindowId: node.windowKindId }];
  if (node.kind === "stack") {
    const windowIds = node.children.map((child) => child.windowKindId);
    return [{ windowIds, activeWindowId: node.activeWindowId ?? windowIds[0] ?? null }];
  }
  const out: { windowIds: string[]; activeWindowId: string | null }[] = [];
  for (const child of node.children) out.push(...oracleStacks(child));
  return out;
}

function oracleSeed(node: WindowLayoutNode, activeWindowId: string | null): string | null {
  const stacks = oracleStacks(node);
  const all = stacks.flatMap((stack) => stack.windowIds);
  if (all.length === 0) return null;
  if (activeWindowId !== null && all.includes(activeWindowId)) return null;
  for (const stack of stacks) if (stack.activeWindowId !== null && stack.windowIds.includes(stack.activeWindowId)) return stack.activeWindowId;
  return all[0] ?? null;
}

function oracleTarget(app: string, mode: string, focusedWindowId: string | null, actionId: string): { kind: string; windowId: string | null } {
  const owners = appOf(app).kinds.filter((kind) => kind.actionIds.includes(actionId)).map((kind) => kind.id);
  const mounted = mountedOf(app, mode).map((instance) => instance.id);
  if (focusedWindowId !== null && mounted.includes(focusedWindowId) && owners.includes(focusedWindowId)) return { kind: "focused", windowId: focusedWindowId };
  for (const id of mounted) if (owners.includes(id)) return { kind: "owner", windowId: id };
  return { kind: "unowned", windowId: null };
}

export function testWindowScope(): void {

  for (const row of fixture.stacks) {
    const stacks = modeLayoutStacksV1(layoutOf(row.app, row.mode));
    assert.deepEqual(stacks.map((stack) => ({ windowIds: [...stack.windowIds], activeWindowId: stack.activeWindowId ?? null })), row.expected.map((stack) => ({ windowIds: [...stack.windowIds], activeWindowId: stack.activeWindowId ?? null })), `${row.id}: stacks`);
    assert.deepEqual(oracleStacks(layoutOf(row.app, row.mode)), row.expected.map((stack) => ({ windowIds: [...stack.windowIds], activeWindowId: stack.activeWindowId ?? null })), `${row.id}: oracle`);
  }

  for (const row of fixture.dockSeed) {
    const layout = layoutOf(row.app, row.mode);
    assert.equal(dockSeedActiveWindowIdV1(modeLayoutStacksV1(layout), row.activeWindowId), row.expected, `${row.id}: seed`);
    assert.equal(oracleSeed(layout, row.activeWindowId), row.expected, `${row.id}: oracle`);
    if (row.expected !== null) {
      assert.equal(dockSeedActiveWindowIdV1(modeLayoutStacksV1(layout), row.expected), null, `${row.id}: idempotent`);
    }
  }

  for (const row of fixture.tabPresentation) {
    const spec = decodeWorldProjectionTemplateId(row.templateId ?? undefined);
    const iconId = spec === null ? row.kindIconId : worldProjectionSpecIconId(spec);
    assert.equal(iconId, row.expectedIconId, `${row.id}: React tab icon`);
  }

  for (const row of fixture.chords) {
    const target = resolveKeybindingTargetWindowV1({ kinds: appOf(row.app).kinds, mounted: mountedOf(row.app, row.mode), focusedWindowId: row.focusedWindowId, actionId: row.actionId });
    assert.equal(target.kind, row.expectedKind, `${row.id}: kind`);
    assert.equal(target.windowId, row.expectedWindowId, `${row.id}: window`);
    assert.deepEqual(oracleTarget(row.app, row.mode, row.focusedWindowId, row.actionId), { kind: row.expectedKind, windowId: row.expectedWindowId }, `${row.id}: oracle`);
    if (target.windowId !== null) {
      assert.ok(mountedOf(row.app, row.mode).some((instance) => instance.id === target.windowId), `${row.id}: target is mounted`);
      assert.ok(appOf(row.app).kinds.find((kind) => kind.id === target.windowId)?.actionIds.includes(row.actionId), `${row.id}: target declares the verb`);
    }
  }

  const splitKinds = [{ id: "results", actionIds: ["setResultAnimation"] }, { id: "model", actionIds: ["addNode"] }];
  const split = [{ id: "model-1", windowKindId: "model" }, { id: "results-a", windowKindId: "results" }, { id: "results-b", windowKindId: "results" }];
  const spaceTarget = (focusedWindowId: string | null, hoveredWindowId: string | null) => resolveKeybindingTargetWindowV1({ kinds: splitKinds, mounted: split, focusedWindowId, hoveredWindowId, actionId: "setResultAnimation" });
  assert.deepEqual(spaceTarget("model-1", "results-b"), { kind: "owner", windowId: "results-b" }, "🖱️ a chord whose verb the focused window lacks addresses the declaring window under the pointer, focused or not");
  assert.deepEqual(spaceTarget("model-1", null), { kind: "owner", windowId: "results-a" }, "no hover: the first declaring window in layout order");
  assert.deepEqual(spaceTarget("model-1", "model-1"), { kind: "owner", windowId: "results-a" }, "a hovered window that does not declare the verb is not its owner");
  assert.deepEqual(spaceTarget("results-a", "results-b"), { kind: "focused", windowId: "results-a" }, "a focused window that declares the verb keeps it over the hover");
  assert.equal(keyboardEventMatchesChord({ key: " ", ctrlKey: false, metaKey: false, shiftKey: false, altKey: false }, "space"), true, "⌨️ the Space key (event.key ' ') matches the chord 'space'");
  assert.equal(keyboardEventMatchesChord({ key: " ", ctrlKey: false, metaKey: false, shiftKey: true, altKey: false }, "space"), false, "Shift+Space is another chord");
  assert.equal(keyboardEventMatchesChord({ key: "s", ctrlKey: false, metaKey: false, shiftKey: false, altKey: false }, "space"), false, "another key never matches");

  for (const row of fixture.unownedHint) {
    assert.equal(keybindingUnownedTextV1(row.locale, row.chord, row.label), row.text, `${row.locale}: hint`);
  }
  assert.equal(keybindingUnownedTextV1("fr", "⌘G", "Add"), `⌘G · Add — ${KEYBINDING_UNOWNED_LABEL.en} | ${KEYBINDING_UNOWNED_LABEL.de}`, "an unknown locale joins every language");
  assert.notEqual(KEYBINDING_UNOWNED_LABEL.en, KEYBINDING_UNOWNED_LABEL.de, "🇩🇪️ the two languages are authored, not copied");
  assert.equal(fixture.unownedHint.filter((row) => row.locale === "de").length, 1, "🇩🇪️ German is pinned by its own row");

  for (const row of fixture.claimedChords.cases) {
    const claimed = appClaimedShellChordsV1(row.keys.map((keys) => ({ keys, action: { action: `app.${keys}` } })), fixture.claimedChords.shellTable, row.overrides);
    assert.deepEqual([...claimed].sort(), [...row.claimed].sort(), `${row.id}: claimed`);
    assert.deepEqual([...reservedShellChordsV1(fixture.claimedChords.shellTable, row.overrides, claimed)].sort(), [...row.reserved].sort(), `${row.id}: reserved`);
  }

  const reserved = reservedShellChordsV1(fixture.reservedChords.shellTable, fixture.reservedChords.overrides);
  assert.deepEqual([...reserved].sort(), [...fixture.reservedChords.expected].sort(), "🛡️ the reserved set");
  for (const row of fixture.reservedChords.cases) {
    assert.equal(chordCarriesAcceleratorV1(row.chord), row.accelerator, `${row.chord}: accelerator`);
    assert.equal(reserved.has(row.chord), row.reserved, `${row.chord}: reserved`);
    const named = new Set(Object.keys(fixture.reservedChords.shellTable).flatMap((controlId) => (fixture.reservedChords.overrides[controlId] ?? fixture.reservedChords.shellTable[controlId]!).split(",").map((key) => key.trim())));
    assert.equal(named.has(row.chord) && row.chord.split("+").slice(0, -1).some((segment) => ["mod", "ctrl", "meta", "cmd"].includes(segment)), row.reserved, `${row.chord}: oracle`);
  }
  assert.equal(SHELL_KEYBINDINGS[fixture.reservedChords.collision.shellControlId], fixture.reservedChords.collision.chord, "the shell table still owns the chord the fixture names");
  assert.equal(TOOL_RUN_STEP_CHORD, fixture.reservedChords.collision.chord, "the tool-run step chord still collides with it");
  assert.ok(reservedShellChordsV1(SHELL_KEYBINDINGS).has(TOOL_RUN_STEP_CHORD), "the live shell table reserves the colliding chord from the app loop");
  assert.ok(!reservedShellChordsV1(SHELL_KEYBINDINGS).has("arrowright"), "a bare arrow is never reserved — the node graph owns it");
  assert.ok(!reservedShellChordsV1(SHELL_KEYBINDINGS).has("mod+shift+g"), "an app chord the shell never names stays the app's");

  const generateOwner = fixture.chords.filter((row) => row.mode === "generate" && row.actionId === "addGeneration");
}

describe("⌨️ window scope", () => {
  it("seeds one active window per mode layout and routes an app-wide chord to the window that owns its verb", () => {
    testWindowScope();
  });
});
