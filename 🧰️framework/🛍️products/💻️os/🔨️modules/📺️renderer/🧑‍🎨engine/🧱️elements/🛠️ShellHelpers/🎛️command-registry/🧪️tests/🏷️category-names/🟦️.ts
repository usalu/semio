import { uiI18n } from "@semio-tech/ui-react";
import { afterEach, describe, expect, it } from "vitest";
import { COMMAND_CATEGORY_LABELS_V1, MENU_BAR_LAYOUT_V1 } from "@semio-tech/framework";
import { commandCategoryLabel, NOTED_OS_COMMAND_LABEL_KEYS_V1 } from "../../🟦️.tsx";
import { shellLabelTextV1 } from "../../../🔩️plumbing/🆔️action-ids/🟦️.ts";

describe("commandCategoryLabel", () => {
  afterEach(() => uiI18n.changeLanguage("en"));

  it.each([
    ["en", ["Help", "View", "Layout", "Own Category"]],
    ["de", ["Hilfe", "Ansicht", "Layout", "Own Category"]],
  ] as const)("names menus as the menu bar does in %s", async (locale, names) => {
    await uiI18n.changeLanguage(locale);
    expect(["help", "view", "layout", "own-category"].map(commandCategoryLabel)).toEqual(names);
  });

  it.each([
    ["en", ["Open", "Artifact", "Document", "Transfer", "History"]],
    ["de", ["Öffnen", "Artefakt", "Dokument", "Übertragen", "Verlauf"]],
  ] as const)("names the framework's categories in %s", async (locale, names) => {
    await uiI18n.changeLanguage(locale);
    expect(["open", "artifact", "document", "transfer", "history"].map(commandCategoryLabel)).toEqual(names);
  });

  it("names every category a menu holds", () => {
    const named = new Set([...Object.keys(COMMAND_CATEGORY_LABELS_V1), ...MENU_BAR_LAYOUT_V1.map((menu) => menu.id), "general", "app", "appearance", "layout", "language"]);
    expect(MENU_BAR_LAYOUT_V1.flatMap((menu) => menu.categories).filter((category) => !named.has(category))).toEqual([]);
  });

  it("records every OS command with both languages, whichever one is shown", async () => {
    await uiI18n.changeLanguage("en");
    const recorded = shellLabelTextV1(NOTED_OS_COMMAND_LABEL_KEYS_V1["os.setLocale"]);
    expect(recorded.en).not.toBe(recorded.de);
    for (const key of Object.values(NOTED_OS_COMMAND_LABEL_KEYS_V1)) expect(Object.values(shellLabelTextV1(key)).every((text) => text !== "" && text !== key)).toBe(true);
  });
});
