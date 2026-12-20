/** 🧭️ The `examples` journey of generation2d, in English and German, on this agent's serve instance.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import fixture from "../../../../../../🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };

function sampleDemoEdges(selector: string, width: number, height: number): number[] | null {
  const canvas = Array.from(document.querySelectorAll<HTMLCanvasElement>(selector))
    .find(candidate => candidate.clientWidth > 0 && candidate.clientHeight > 0);
  const context = canvas?.getContext("2d");
  if (!canvas || !context) return null;
  const scale = canvas.width / canvas.clientWidth;
  const centerX = canvas.width / 2;
  const centerY = canvas.height / 2;
  const radius = Math.max(1, Math.ceil(scale / 2));
  const darkest = (x: number, y: number): number => {
    const left = Math.floor(centerX + x * scale) - radius;
    const top = Math.floor(centerY + y * scale) - radius;
    const side = radius * 2 + 1;
    const pixels = context.getImageData(left, top, side, side).data;
    let minimum = 255;
    for (let offset = 0; offset < pixels.length; offset += 4) {
      minimum = Math.min(minimum, (pixels[offset]! + pixels[offset + 1]! + pixels[offset + 2]!) / 3);
    }
    return minimum;
  };
  return [
    darkest(-width / 2, 0) - darkest(width / 2, 0),
    darkest(-width / 2, height) - darkest(width / 2, height),
    darkest(0, -height / 2) - darkest(0, height / 2),
    darkest(width, -height / 2) - darkest(width, height / 2),
  ];
}

async function verifyDemoRectangle(page: MatrixPageV1, signal: AbortSignal): Promise<void> {
  const width = fixture.steps.find(step => step.action === "initial")!.width;
  const surface = '[data-surface-id="generation2d.view.preview"] canvas';
  signal.throwIfAborted();
  const contrasts = await page.probe<number[] | null>(
    `(${sampleDemoEdges.toString()})(${JSON.stringify(surface)},${width},${fixture.height})`,
  );
  if (contrasts === null || contrasts.some(contrast => contrast < 4)) {
    throw Error(`The Demo rectangle outline has not been painted (edge contrasts: ${JSON.stringify(contrasts)})`);
  }
}


const verifiers = { verify: { "demo-rectangle": verifyDemoRectangle } };
await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "examples", test, verifiers);
