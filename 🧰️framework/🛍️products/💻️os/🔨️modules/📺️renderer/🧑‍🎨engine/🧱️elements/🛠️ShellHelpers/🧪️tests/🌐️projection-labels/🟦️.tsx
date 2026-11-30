import { renderToStaticMarkup } from "react-dom/server";
import { uiI18n } from "@semio-tech/ui-react";
import { createWorldProjectionTemplates, worldProjectionDefaults, worldProjectionOrientationLabel, worldProjectionSpecLabel, WorldProjectionKindSwitch } from "@semio-tech/framework/infinite/world/r3f";
import { afterEach, describe, expect, it } from "vitest";
import fixture from "../../../🐚️Shell/🧪️tests/🧫️fixtures/🎥️projection-labels/🔣️.json" with { type: "json" };

type Row = { readonly id: string; readonly en: string; readonly de: string };
const TEMPLATE_IDS: Readonly<Record<string, string>> = { parallel: "parallel", orthographic: "orthographic", axonometric: "axonometric", axonometricIsometric: "axonometric-isometric", axonometricDimetric: "axonometric-dimetric", axonometricTrimetric: "axonometric-trimetric", oblique: "oblique", obliqueCabinet: "oblique-cabinet", obliqueCavalier: "oblique-cavalier", obliqueMilitary: "oblique-military", perspective: "perspective", onePoint: "one-point", twoPoint: "two-point", threePoint: "three-point", curvilinear: "curvilinear" };
const flatten = (rows: readonly { readonly id: string; readonly label: string; readonly children?: readonly { readonly id: string; readonly label: string }[] }[]): { readonly id: string; readonly label: string }[] => rows.flatMap((row) => [{ id: row.id, label: row.label }, ...flatten((row.children ?? []) as never)]);

afterEach(async () => {
  await uiI18n.changeLanguage("en");
});

describe("projection template labels follow the shell language", () => {
  for (const language of ["en", "de"] as const) {
    it(`labels every template and orientation in ${language}, as the shared fixture states`, async () => {
      await uiI18n.changeLanguage(language);
      const byId = new Map(flatten(createWorldProjectionTemplates({ controllerId: "t" })).map((row) => [row.id, row.label]));
      for (const row of fixture.templates as readonly Row[]) expect(byId.get(TEMPLATE_IDS[row.id]!), row.id).toBe(row[language]);
      expect(byId.size).toBe(fixture.templates.length);
      const views = { viewPlan: "plan", viewTop: "top", viewBottom: "bottom", viewFront: "front", viewBack: "back", viewLeft: "left", viewRight: "right" } as const;
      for (const row of fixture.orientations as readonly Row[]) {
        const label = row.id === "free" ? worldProjectionOrientationLabel({ type: "free" }) : worldProjectionOrientationLabel({ type: "cardinal", view: views[row.id as keyof typeof views] });
        expect(label, row.id).toBe(row[language]);
      }
      expect(worldProjectionSpecLabel(worldProjectionDefaults("orthographic"))).toBe((fixture.templates as readonly Row[]).find((row) => row.id === "orthographic")![language]);
    });
  }

  it("renders the German projection tree as markup and the English one after the language changes", async () => {
    const markup = () => renderToStaticMarkup(<WorldProjectionKindSwitch id="pane" spec={worldProjectionDefaults("threePoint")} onSpecChange={() => {}} />);
    const texts = (html: string) => new Set([...html.matchAll(/>([^<>]+)</g)].map((match) => match[1]!));
    await uiI18n.changeLanguage("de");
    const german = texts(markup());
    for (const label of ["Parallel", "Orthografisch", "Axonometrie", "Isometrie", "Schrägprojektion", "Kabinett", "Perspektive", "3-Punkt", "Kurvilinear"]) expect(german.has(label), label).toBe(true);
    for (const english of ["Orthographic", "Axonometric", "Isometric", "Oblique", "Perspective", "3-Point", "Curvilinear"]) expect(german.has(english), english).toBe(false);
    await uiI18n.changeLanguage("en");
    const english = texts(markup());
    for (const label of ["Orthographic", "Axonometric", "Isometric", "Oblique", "Perspective", "3-Point", "Curvilinear"]) expect(english.has(label), label).toBe(true);
  });
});
