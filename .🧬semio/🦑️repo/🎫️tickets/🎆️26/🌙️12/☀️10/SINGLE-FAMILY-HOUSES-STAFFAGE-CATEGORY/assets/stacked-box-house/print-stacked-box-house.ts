/** 🖨️ Print suitability of the candidate document of this folder at the given scales alone: `bun print-stacked-box-house.ts 500 200@350` prints (a scale, a representation at another denominator of its band, or one drawing of the set as `500:elevation-north`) what `measureSuitability` of the product measures under the default print profile (smallest feature, gap and stroke), the fast inner loop of the PRINT part of `r3-validate.ts`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { planOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";

const document = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8"));
const asset = document.asset ?? document;
for (const argument of process.argv.slice(2)) {
  const [what, at] = argument.split("@");
  const [scale, drawing] = what!.split(":");
  const started = Date.now();
  const subject = drawing === undefined ? asset : (planOf(asset as never, Number(scale), drawing as never) as { asset: typeof asset }).asset;
  const { profile: _profile, ...rest } = measureSuitability(subject as never, subject.representations[scale!] as never, Number(at ?? scale), DEFAULT_PRINT_PROFILE) as Record<string, unknown>;
  console.log(argument, JSON.stringify(rest).slice(0, 2400), `${Date.now() - started} ms`);
}
