/** 🐿️ On the trunk the squirrel hangs by its claws: hooked in the bark they pull as well as press, which a pressed contact patch cannot. The four bark grips are declared as what the clip text calls them, supports (pins), so the climb is held by the claws and not judged as feet standing on a wall.
 * @see ../declare.ts */
import type { Fix } from "../declare.ts";

const fix: Fix = (asset) => {
  for (const anchor of asset.anchors as { id: string; kind: string; support?: string }[]) if (anchor.id.startsWith("bark-")) Object.assign(anchor, { kind: "support", support: "pin" });
};

export default fix;
