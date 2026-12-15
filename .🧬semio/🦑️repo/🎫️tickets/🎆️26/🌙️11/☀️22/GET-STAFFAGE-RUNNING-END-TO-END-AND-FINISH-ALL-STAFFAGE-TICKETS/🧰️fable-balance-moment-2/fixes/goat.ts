/** 🐐️ Reared up to browse, the goat stood with its centre of mass 25 to 45 mm ahead of its hind hooves for the whole 3.5 s of browsing. A goat that browses upright brings its haunches under its body: the browsing keys now stand further back over the planted hind hooves (a key pose of the upright pose with its root moved). The rise and the descent stay refused: the forehooves leave the ground while the trunk is still level, 0.26 m of overhang that a goat clears with a thrust of its forelegs, which an asset without inertial forces cannot say.
 * @see ../kit.ts — `shiftRoot` */
import type { Fix } from "../fix.ts";
import { clipOf, failing, limbOf, shiftRoot } from "../kit.ts";

const fix: Fix = (asset, say) => {
  const out = shiftRoot(asset, clipOf(asset, "browse-rear"), 2.4, 5.9, "browsing-balanced", { title: { en: "Browsing upright, over the hooves", de: "Aufgerichtet äsend, über den Hufen" }, description: { en: "Reared up on the hind legs to browse, the haunches brought under the body so that the weight stands over the hind hooves.", de: "Zum Äsen auf den Hinterbeinen aufgerichtet, die Hinterhand unter den Körper gebracht, so dass das Gewicht über den Hinterhufen steht." } }, -0.1, [limbOf(asset, "thigh-hn", "contact-hn"), limbOf(asset, "thigh-hf", "contact-hf")]);
  const left = failing(asset, out.clip);
  say(`browse-rear: ${left.length} instant(s) refused (${left.filter((instant) => instant.t >= 2.4 && instant.t <= 5).length} of them while browsing), limb miss ${(out.miss * 1000).toFixed(2)} mm`);
};

export default fix;
