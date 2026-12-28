/** 🧲️ Which framework-injected verbs a window's Actions pane can ever list, over the real describe output of the host fixture component (`🔌️plugin/🖥️host/🧪️testing/🧩️component/🔣️.json`); the Rust twin is the manifest `🔬️pane-eligibility` law. The History family stays on the framework History rail; the verbs that are not window-local never render in the pane. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { actionIsPanelEligibleV1, resolveWindowActions, resolveWindowPaneActionsV1 } from "@semio-tech/framework";

const shared = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🧲️pane-eligibility.json"), "utf8")) as { rows: { id: string; kind: string; inPalette: boolean; eligible: boolean; viewerEligible?: boolean }[] };

const fixture = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../../../🔌️plugin/🖥️host/🧪️testing/🧩️component/🔣️.json"), "utf8"));
const apps = fixture.manifest.apps as { id: string; actions: { id: string; kind: string; inPalette: boolean }[]; windowKinds: { actions?: { id: string; kind: string; inPalette: boolean }[] }[] }[];
const HISTORY_FAMILY = ["undo", "redo", "commitCheckpoint", "createAlternative", "switchAlternative", "checkoutCheckpoint", "revertToCommand", "historyEditBegin", "historyEditInput", "historyEditUseSelection", "historyEditWithdraw", "historyEditAccept", "historyEditDiscard", "historyEditFinalize", "historyEditCommit", "historyEditBack", "historyEditExit", "historyEditCancelReplay", "historyEditRerun"];
const NEVER_IN_PANE = ["setActiveUtility", "setActiveTool", "startIntroduction", "startTutorial", "recordTutorial", "setHistoryCommandFilter", "noteShellCommand", "cancelTypedOperation", "hostEvent"];

describe("🧲️ window Actions pane eligibility", () => {
  it("offers exactly the eligible rows of the shared fixture (the Rust twin answers the same rows)", () => {
    const app = { windowKinds: [{ actions: [], interactions: ["items"] }], actions: shared.rows.map((row) => ({ id: row.id, kind: row.kind, inPalette: row.inPalette })) };
    for (const role of ["viewer", "editor"] as const) {
      const offered = resolveWindowPaneActionsV1({ ...app, role } as never, app.windowKinds[0] as never).map((action) => action.id);
      for (const row of shared.rows) {
        const eligible = role === "viewer" ? row.viewerEligible ?? row.eligible : row.eligible;
        expect(offered.includes(row.id), `${role} ${row.id}`).toBe(eligible && row.inPalette);
      }
    }
  });

  const editor = apps.find((app) => app.id.endsWith("#editor"))!;
  const pane = (app: typeof editor) => app.windowKinds.flatMap((kind) => resolveWindowPaneActionsV1(app as never, kind as never).map((action) => action.id));

  it("declares every History family id as a history-kind action", () => {
    const kinds = new Map(editor.actions.map((action) => [action.id, action.kind]));
    for (const id of HISTORY_FAMILY) expect(kinds.get(id), id).toBe("history");
  });

  it("lists no History family id in any window pane, although the palette flag alone would list six of them", () => {
    for (const app of apps) {
      const listed = pane(app);
      for (const id of HISTORY_FAMILY) expect(listed, `${app.id} ${id}`).not.toContain(id);
    }
    const paletteOnly = (app: typeof editor) => app.windowKinds.flatMap((kind) => resolveWindowActions(app as never, kind as never).filter((action) => action.inPalette).map((action) => action.id));
    expect(paletteOnly(editor)).toEqual(expect.arrayContaining(["undo", "redo", "commitCheckpoint", "createAlternative", "switchAlternative", "checkoutCheckpoint"]));
  });

  it("never lists a verb that is not window-local", () => {
    for (const app of apps) for (const id of NEVER_IN_PANE) expect(pane(app), `${app.id} ${id}`).not.toContain(id);
  });

  it("keeps the window-local clipboard verbs in the pane", () => {
    expect(pane(editor)).toEqual(expect.arrayContaining(["copy", "cut", "paste"]));
    expect(actionIsPanelEligibleV1({ id: "copy", kind: "clipboard" })).toBe(true);
    expect(actionIsPanelEligibleV1({ id: "toolRunStart", kind: "history" })).toBe(false);
  });
});
