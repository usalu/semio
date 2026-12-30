import React, { useRef } from "react";
import { createRoot } from "react-dom/client";
import { DEFAULT_UI_DRIVER, UiDriverProvider } from "@semio-tech/ui-react";
import { WorldTerrainCompass } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️compass/🪧️control/🟦️.tsx";
import { createTerrainCompassStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️compass/🟦️.ts";
import { CanvasChartReadoutV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📈️chart-readout/🟦️.tsx";
import chart from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📈️chart/🎯️readout/🧪️tests/🧫️fixtures/🔣️.json";

const calls: string[] = [], first = createTerrainCompassStore(), second = createTerrainCompassStore();
first.pilot(view => calls.push(`a:${view}`)); second.pilot(view => calls.push(`b:${view}`));
function View({ id, locale }: { id: "a" | "b"; locale: string }) {
  const ref = useRef<HTMLDivElement>(null), store = id === "a" ? first : second;
  return <section data-slot="window" id={`window-${id}`}><div ref={ref} tabIndex={0} data-testid={`terrain-${id}`}>
    <CanvasChartReadoutV1 layersJson={JSON.stringify(chart.charts[0]!.records)} camera={{ current: { x: 320, y: 160, zoom: 1 } }} surface={ref} viewportWidth={640} viewportHeight={320} />
    <WorldTerrainCompass store={store} locale={locale} hostRef={ref} keyBound={event => event.key === "3"} />
  </div></section>;
}
createRoot(document.getElementById("root")!).render(<UiDriverProvider driver={DEFAULT_UI_DRIVER}><View id="a" locale="en" /><View id="b" locale="de" /></UiDriverProvider>);
Object.assign(window, { terrainFixture: { calls: () => [...calls], clear: () => { calls.length = 0; } } });
