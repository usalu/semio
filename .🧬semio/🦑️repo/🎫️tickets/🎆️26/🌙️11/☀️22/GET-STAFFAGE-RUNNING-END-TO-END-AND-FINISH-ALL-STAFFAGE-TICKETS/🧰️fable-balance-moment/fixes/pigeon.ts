/** 🕊️ In the take-off the downstroke begins at 0.22 s and the body pitches forward past the toes from 0.30 s: from then on the wings carry the bird, not the feet, although the toes still trail on the ground until the legs are stretched. The feet therefore stop carrying at 0.30 s (where the flight metabolism of the clip begins as well) and the wing-borne flight phase starts there; nothing is re-keyed.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, moveEvents, reword, spans } from "./hold.ts";

const fix: Fix = (asset) => {
  const clip = clipOf(asset, "take-off"), phases = clip.phases as { id: string; fromS: number; toS: number }[];
  spans(clip, [{ anchor: "contact-n", fromS: 0, toS: 0.3 }, { anchor: "contact-f", fromS: 0, toS: 0.3 }]);
  moveEvents(clip, "contact-n", [0, 0.3]);
  moveEvents(clip, "contact-f", [0, 0.3]);
  phases.find((phase) => phase.id === "push-off")!.toS = 0.3;
  phases.find((phase) => phase.id === "flight")!.fromS = 0.3;
  reword(asset, "the feet leave the ground at 0.36 s and three wing positions follow in climbing flight (about 0.36 s without ground contact).", "the feet stop carrying at 0.30 s, when the downstroke bears the bird and the toes only trail on the ground until the legs are stretched at 0.36 s, and three wing positions follow in climbing flight (about 0.42 s carried by the wings).");
  reword(asset, "die Füße verlassen den Boden bei 0,36 s, danach folgen drei Flügelstellungen im Steigflug (etwa 0,36 s ohne Bodenkontakt).", "die Füße tragen ab 0,30 s nicht mehr, wenn der Abschlag den Vogel trägt und die Zehen nur noch über den Boden schleifen, bis die Beine bei 0,36 s gestreckt sind, danach folgen drei Flügelstellungen im Steigflug (etwa 0,42 s von den Flügeln getragen).");
  reword(asset, "Near foot leaves the ground", "Near foot stops carrying");
  reword(asset, "Far foot leaves the ground", "Far foot stops carrying");
  reword(asset, "Naher Fuß verlässt den Boden", "Naher Fuß trägt nicht mehr");
  reword(asset, "Ferner Fuß verlässt den Boden", "Ferner Fuß trägt nicht mehr");
};

export default fix;
