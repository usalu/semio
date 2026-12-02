/** 🏐️ Entry of the volleyball teaching website: loads the semio styles and mounts the volleyball app on `#root`.
 * The document assumes no language; the app sets `lang` once it knows its reader's language.
 * @see ./🛟️recovery/🟦️.ts — restores the original pathname when the site mounts
 * @see ./🎨️.css — the semio design system chain the site renders with
 * @see ./🎯️targets/⚛️react/📚️app/🟦️.tsx — the site app */
import { STALE_CHUNK_MOUNTED_EVENT } from "./🛟️recovery/🟦️.ts";
import "./🎨️.css";
import { mountVolleyball } from "./🎯️targets/⚛️react/📚️app/🟦️.tsx";

const root = document.getElementById("root");
if (root) {
  mountVolleyball(root);
  window.dispatchEvent(new Event(STALE_CHUNK_MOUNTED_EVENT));
}
