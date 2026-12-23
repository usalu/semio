/** 🚦️ The transfer row of the sync card says what moves, how far in megabytes and what the button does, in each language. */
import { renderToStaticMarkup } from "react-dom/server";
import { setUiLocale } from "@semio-tech/ui-react";
import { describe, expect, test } from "vitest";
import { PayloadTransferRow } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🔄️ShellSync/🟦️.tsx";

const said = [
  { locale: "en", direction: "upload", paused: false, texts: ["Uploading 3.4 of 11.2 MB", "Cancel"] },
  { locale: "en", direction: "upload", paused: true, texts: ["Upload stopped at 3.4 of 11.2 MB. The change stays on this device.", "Retry"] },
  { locale: "en", direction: "fetch", paused: false, texts: ["Downloading 3.4 of 11.2 MB", "Cancel"] },
  { locale: "de", direction: "upload", paused: false, texts: ["3,4 von 11,2 MB werden hochgeladen", "Abbrechen"] },
  { locale: "de", direction: "fetch", paused: true, texts: ["Laden bei 3,4 von 11,2 MB angehalten.", "Erneut versuchen"] },
] as const;

describe("payload transfer row", () => {
  test.each(said)("$locale $direction paused=$paused", async ({ locale, direction, paused, texts }) => {
    await setUiLocale(locale);
    const markup = renderToStaticMarkup(<PayloadTransferRow uiLocale={locale} onPaused={() => {}} transfer={{ direction, completedBytes: 3_400_000, totalBytes: 11_200_000, waiting: false, paused }} />);
    for (const text of texts) expect(markup).toContain(text);
    expect(markup).toContain('value="3400000" max="11200000"');
  });
});
