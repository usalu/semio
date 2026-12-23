/** 🎨️ A web canvas shows the colours shared with the native canvas: solid, gradient, multiply and screen. */
import { createCanvas } from "@napi-rs/canvas";
import { expect, it } from "vitest";
import fixture from "../🧫️fixtures/🎨️colour-space/🔣️.json";

const width = 256;
const css = (color: readonly number[]): string => `rgb(${color.join(",")})`;

for (const example of fixture.cases) {
  it(example.name, () => {
    const context = createCanvas(width, 1).getContext("2d");
    if (example.backdrop) {
      context.fillStyle = css(example.backdrop);
      context.fillRect(0, 0, width, 1);
    }
    context.globalCompositeOperation = (example.blend ?? "source-over") as typeof context.globalCompositeOperation;
    const gradient = context.createLinearGradient(0, 0, width, 0);
    for (const stop of example.stops) gradient.addColorStop(stop.offset, css(stop.color));
    context.fillStyle = gradient;
    context.fillRect(0, 0, width, 1);
    for (const probe of example.probes) {
      const pixel = context.getImageData(Math.floor(probe.offset * width), 0, 1, 1).data;
      probe.rgb.forEach((channel, index) => expect(Math.abs(pixel[index]! - channel), `channel ${index} at ${probe.offset}: ${pixel[index]}`).toBeLessThanOrEqual(fixture.tolerance));
    }
  });
}
