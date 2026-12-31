import { expect, test } from "bun:test";
import { selectSiteEditorV1 } from "../🧭️editor/🟦️.ts";
import type { PlaygroundSiteV1 } from "../../../../🌐️site/📄️pages/🟦️.ts";
import cases from "./🧫️fixtures/site-editor-selection.json" with { type: "json" };

for (const fixture of cases) {
  test("the local candidate only includes its requested editor " + JSON.stringify(fixture), () => {
    const site: PlaygroundSiteV1 = {
      version: 1,
      title: { en: "Nest", de: "Nest" },
      purpose: { en: "Arrange parts", de: "Teile anordnen" },
      icon: "icon.svg",
      budgetBytes: 300000000,
      staticLocalStorage: fixture.staticLocalStorage,
      editors: fixture.editors.map(variant => ({
        variant,
        name: { en: variant, de: variant },
        purpose: { en: "Arrange parts", de: "Teile anordnen" },
        picture: variant + ".svg",
      })),
      engines: ["editor"],
    };
    if (!fixture.accept) {
      expect(() => selectSiteEditorV1(site, fixture.request)).toThrow();
      return;
    }
    const selected = selectSiteEditorV1(site, fixture.request);
    expect(selected).toEqual({ ...site, editors: [site.editors.find(editor => editor.variant === fixture.request)!] });
    expect(site.editors.map(editor => editor.variant)).toEqual(fixture.editors);
  });
}
