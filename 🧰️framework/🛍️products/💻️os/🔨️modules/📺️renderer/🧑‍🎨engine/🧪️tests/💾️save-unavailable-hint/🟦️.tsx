/** 💾️ The Save command row's "unavailable" hint and `saveNaturalFile`'s refusal read the SAME program: the focused one, spawned programs included. A spawned program in time travel disables Save while the primary's history is idle, and the other way round. */
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { buildCommandCategoryTree } from "../../🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { documentTransferNoticeTextV1, saveCommandUnavailableReasonV1 } from "../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import { programHistoryKeyV1, programTimeTravelActiveV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import { resolveSyncTargetSessionV1 } from "../../🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔶️scope/🟦️.ts";

const app = (id: string) => ({ id, controllerId: `${id}-controller`, windowKinds: [], modes: [], commands: [], actions: [] });
const primary = { pluginId: "host", instanceId: 1, app: app("host"), viewState: {} };
const spawned = { id: "note-a", pluginId: "note", appId: "note", instanceId: 7 };
const panel = (activeSpawnedId: string | null) => ({ activeSpawnedId, spawnedApps: [spawned] });
const loadedPlugins = [{ handle: { pluginId: "note" }, manifest: { apps: [app("note")] } }];
const focused = (activeSpawnedId: string | null) => resolveSyncTargetSessionV1({ session: primary as never, panel: panel(activeSpawnedId) as never, hostMode: true, loadedPlugins: loadedPlugins as never, retired: () => false });
const saveEntry = { address: { owner: { app: { pluginId: "note", appId: "note" } }, commandId: "saveArtifactFile" }, definition: { id: "saveArtifactFile", label: "Save File", category: "transfer", iconId: "save", kind: "shell", args: [], keybindings: [], inPalette: true, semantics: {} } } as never;

describe("💾️ Save unavailable hint reads the focused program", () => {
  const spawnedInTimeTravel = { [programHistoryKeyV1(spawned)]: { timeTravel: { stage: "finalizing" } } };
  const primaryInTimeTravel = { [programHistoryKeyV1(primary)]: { timeTravel: { stage: "finalizing" } } };
  const reasonFor = (history: object, activeSpawnedId: string | null, locale = "en") => saveCommandUnavailableReasonV1("saveArtifactFile", programTimeTravelActiveV1(history, focused(activeSpawnedId)), locale);

  it("disables Save for a focused spawned program in time travel although the primary is idle", () => {
    expect(focused("note-a")?.pluginId).toBe("note");
    expect(reasonFor(spawnedInTimeTravel, "note-a")).toBe(documentTransferNoticeTextV1("file-save-history-active", "", "en"));
    expect(reasonFor(spawnedInTimeTravel, null)).toBeUndefined();
  });

  it("leaves Save available for a focused spawned program while only the primary is in time travel", () => {
    expect(reasonFor(primaryInTimeTravel, "note-a")).toBeUndefined();
    expect(reasonFor(primaryInTimeTravel, null)).toBe(documentTransferNoticeTextV1("file-save-history-active", "", "en"));
  });

  it("answers in both languages and only for Save", () => {
    expect(reasonFor(spawnedInTimeTravel, "note-a", "de")).toBe(documentTransferNoticeTextV1("file-save-history-active", "", "de"));
    expect(reasonFor(spawnedInTimeTravel, "note-a", "de")).not.toBe(reasonFor(spawnedInTimeTravel, "note-a", "en"));
    expect(saveCommandUnavailableReasonV1("openArtifactFile", true, "en")).toBeUndefined();
  });

  it("renders the Save row disabled with the reason and without a click handler, or live otherwise", () => {
    const onExecute = vi.fn();
    const reason = (entry: { definition: { id: string } }) => saveCommandUnavailableReasonV1(entry.definition.id, programTimeTravelActiveV1(spawnedInTimeTravel, focused("note-a")), "en");
    const disabled = buildCommandCategoryTree([saveEntry], null, {}, onExecute, vi.fn(), vi.fn(), vi.fn(), reason).sections[0]!.items![0]!;
    expect(disabled.onClick).toBeUndefined();
    render(<div>{disabled.label}</div>);
    expect(screen.getByText(documentTransferNoticeTextV1("file-save-history-active", "", "en"), { exact: false })).toBeTruthy();
    const live = buildCommandCategoryTree([saveEntry], null, {}, onExecute, vi.fn(), vi.fn(), vi.fn(), () => undefined).sections[0]!.items![0]!;
    (live.onClick as () => void)();
    expect(onExecute).toHaveBeenCalledTimes(1);
  });
});

it("keeps the plain Save alongside its localized checked archive choice", () => {
  const onExecute = vi.fn();
  const alternatives = () => [{ id: "ifczip", label: "IFCZIP speichern", args: { transportId: "ifczip" } }];
  const tree = (reason?: string) => buildCommandCategoryTree([saveEntry], null, {}, onExecute, vi.fn(), vi.fn(), vi.fn(), () => reason, "note-session", alternatives);
  const items = tree().sections[0]!.items!;
  expect(items.map(item => item.label)).toEqual(["Save File", "IFCZIP speichern"]);
  (items[0]!.onClick as () => void)();
  (items[1]!.onClick as () => void)();
  expect(onExecute.mock.calls).toEqual([[saveEntry], [saveEntry, { transportId: "ifczip" }]]);
  const disabled = tree("Unavailable").sections[0]!.items!;
  expect(disabled).toHaveLength(2);
  expect(disabled.every(item => item.onClick === undefined)).toBe(true);
  render(<div>{disabled[1]!.label}</div>);
  expect(screen.getByText("IFCZIP speichern").getAttribute("aria-disabled")).toBe("true");
});
