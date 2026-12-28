/** 🚪️ The thumbnail path of the browser, exposed to the headless test. */
import { paintPictureV1 } from "../../../🖼️thumbnail/🎨️paint/🟦️.ts";
import { thumbnailV1 } from "../../../🖼️thumbnail/🟦️.ts";

Object.assign(window, {
  async thumbnail(svg: string): Promise<number[] | null> {
    const painted = await thumbnailV1(new TextEncoder().encode(svg), paintPictureV1, new AbortController().signal);
    return painted && [...painted];
  },
});
