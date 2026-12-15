/** 🚰️ Reinstalled, the pump stands on its four foot corners and the emptied half pallet with the blanking plates on it still rests on the plant room floor 1.2 m aside: the four pallet contacts are declared in the two reinstalled poses and for the whole run-up, so the pump foot no longer carries what stands beside it.
 * @see ../declare.ts */
import type { Fix } from "../declare.ts";

const PALLET = ["pallet-ground-0", "pallet-ground-1", "pallet-ground-2", "pallet-ground-3"];

const fix: Fix = (asset) => {
  for (const pose of asset.poses) if (pose.id.startsWith("reinstalled")) (pose.contacts as string[]).push(...PALLET);
  const clip = asset.clips.find((candidate) => candidate.id === "run-up")!;
  (clip.contacts as { anchor: string; fromS: number; toS: number }[]).push(...PALLET.map((anchor) => ({ anchor, fromS: 0, toS: clip.durationS })));
  const note = asset.structure.assumptions!.find((text) => text.en.includes("one rigid body"))! as { en: string; de: string };
  note.en = "The solver treats the whole asset as one rigid body: in the lifted pose the 12.9 kg of pallet left on the floor are counted in the sling reactions; in the reinstalled poses the pump stands on its four foot corners and the pallet with the blanking plates on it rests 1.2 m aside on its own four floor contacts, so the eight contacts share the weight as those of one body.";
  note.de = "Der Löser behandelt das ganze Asset als einen starren Körper: in der gehobenen Pose gehen die 12.9 kg der am Boden stehenden Palette in die Reaktionen des Gehänges ein; in den Einbauposen steht die Pumpe auf ihren vier Fußecken und die Palette mit den Blindscheiben darauf 1,2 m daneben auf ihren eigenen vier Bodenkontakten, sodass die acht Kontakte das Gewicht wie die eines Körpers teilen.";
};

export default fix;
