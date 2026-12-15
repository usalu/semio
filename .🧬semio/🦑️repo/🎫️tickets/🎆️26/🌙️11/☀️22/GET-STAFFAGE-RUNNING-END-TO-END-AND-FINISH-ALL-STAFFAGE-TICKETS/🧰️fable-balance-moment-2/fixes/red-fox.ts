/** 🦊️ Before the mousing pounce the forepaws leave the ground a tenth of a second ahead of the hind paws, and for that tenth the keys left the centre of mass 55 mm ahead of the hind paws: nothing stood under it. A fox rocks back onto its haunches before it springs: from 1.4 s the body moves back over its four planted paws (50 mm, a key pose of the crouch with its root moved) and from 1.5 s, when the forepaws lift, it stands 105 mm back over the hind paws, which then carry it alone; the leap itself is the ballistic phase it was.
 * @see ../kit.ts — `shiftRoot` */
import type { Fix } from "../fix.ts";
import { clipOf, failing, limbOf, line, shiftRoot } from "../kit.ts";

const fix: Fix = (asset, say) => {
  const limbs = [limbOf(asset, "thigh-hn", "contact-hn"), limbOf(asset, "thigh-hf", "contact-hf"), limbOf(asset, "humerus-fn", "contact-fn"), limbOf(asset, "humerus-ff", "contact-ff")];
  const rock = shiftRoot(asset, clipOf(asset, "mousing-pounce"), 1.4, 1.45, "mousing-rock-back", { title: { en: "Mousing crouch, rocking back", de: "Mäuseln, im Zurückwiegen" }, description: { en: "The mousing crouch on its way back onto the haunches: all four paws still planted, the weight moving towards the hind paws.", de: "Die geduckte Haltung beim Mäuseln auf dem Weg zurück auf die Hinterhand: alle vier Pfoten stehen noch, das Gewicht wandert zu den Hinterpfoten." } }, -0.05, limbs);
  const out = shiftRoot(asset, rock.clip, 1.5, 1.6, "mousing-haunches", { title: { en: "Mousing crouch, on the haunches", de: "Mäuseln, auf der Hinterhand" }, description: { en: "Rocked back onto the haunches just before the pounce: the weight stands over the hind paws, the forepaws have lifted.", de: "Kurz vor dem Sprung auf die Hinterhand zurückgewiegt: das Gewicht steht über den Hinterpfoten, die Vorderpfoten sind abgehoben." } }, -0.105, limbs.slice(0, 2));
  for (const instant of failing(asset, out.clip)) say(line(instant));
  say(`mousing-pounce: ${failing(asset, out.clip).length} instant(s) refused, limb miss ${(rock.miss * 1000).toFixed(2)} mm rocking back, ${(out.miss * 1000).toFixed(2)} mm on the haunches`);
};

export default fix;
