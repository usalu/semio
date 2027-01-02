import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { uiI18n } from "@semio-tech/ui-react";
import { SceneTransferProgress } from "./🚦️transfer-progress.tsx";
import fixture from "./🚦️transfer-progress.cases.json";

test("shows accessible scene transfer state", async () => {
  await uiI18n.changeLanguage("en");
  for (const row of fixture.cases) {
    const html = renderToStaticMarkup(<SceneTransferProgress {...row} shown={true} canRetry={true} canCancel={true} canRestart={true} retry={() => {}} cancel={() => {}} restart={() => {}} />);
    expect(html).toContain(row.message);
    expect(html.includes("<progress")).toBe(row.progressVisible);
  }
  await uiI18n.changeLanguage("de");
  const html = renderToStaticMarkup(<SceneTransferProgress cancelled shown={true} canRestart restart={() => {}} retry={() => {}} cancel={() => {}} />);
  expect(html).toContain("Laden der Oberfläche abgebrochen.");
  expect(html).toContain("Laden neu starten");
});
