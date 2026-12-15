/** 🌡️ Reinstalled, the trough stands on its four levelling brackets and the two bearers with the rolled grille on them still lie on the slab 2.3 m aside: the four bearer contacts are declared in the two reinstalled poses and for the whole heat-up, so the trough feet no longer carry what lies beside them.
 * @see ../declare.ts */
import type { Fix } from "../declare.ts";

const BEARERS = ["bearer-ground-0", "bearer-ground-1", "bearer-ground-2", "bearer-ground-3"];

const fix: Fix = (asset) => {
  for (const pose of asset.poses) if (pose.id.startsWith("reinstalled")) (pose.contacts as string[]).push(...BEARERS);
  const clip = asset.clips.find((candidate) => candidate.id === "heat-up")!;
  (clip.contacts as { anchor: string; fromS: number; toS: number }[]).push(...BEARERS.map((anchor) => ({ anchor, fromS: 0, toS: clip.durationS })));
  const note = asset.structure.assumptions!.find((text) => text.en.includes("one rigid body"))! as { en: string; de: string };
  note.en = "The solver treats the whole asset as one rigid body: carried, the 3.6 kg of bearers and the 5.5 kg grille coil left on the floor are counted in the reactions of the carriers; reinstalled, the trough stands on its four levelling brackets and the bearers with the grille coil lie 2.3 m aside on their own four floor contacts, so the eight contacts share the weight as those of one body.";
  note.de = "Der Löser behandelt das ganze Asset als einen starren Körper: getragen gehen die 3.6 kg der Kanthölzer und die 5.5 kg der Rostrolle, die am Boden liegen, in die Reaktionen der Träger ein; eingebaut steht die Wanne auf ihren vier Nivellierwinkeln und die Kanthölzer mit der Rostrolle liegen 2,3 m daneben auf ihren eigenen vier Bodenkontakten, sodass die acht Kontakte das Gewicht wie die eines Körpers teilen.";
};

export default fix;
