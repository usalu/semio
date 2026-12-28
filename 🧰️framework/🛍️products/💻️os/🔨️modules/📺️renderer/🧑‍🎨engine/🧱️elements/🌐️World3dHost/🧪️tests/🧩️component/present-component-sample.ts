import type { createWorldComponentPreview } from "../../🧱️instance-layers/🧬️component-preview/🟦️.ts";

type Preview = ReturnType<typeof createWorldComponentPreview>;

/** 🧪️ Complete a staged sample before comparing its mesh with the reference geometry. */
export function presentComponentSample(preview: Preview, ...args: Parameters<Preview["stage"]>): void {
  const work = preview.stage(...args);
  let result = work.next();
  while (!result.done) result = work.next();
  if (!result.value || !preview.canPresent()) throw new Error("Component sample could not be presented");
  preview.present();
}
