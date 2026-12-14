/** 🎸️ Authors the three half-way keys of the guitar's `carry` clip in which the guitar turns as poses of their own: `author-guitar.ts <asset json> [--write]`.
 *
 * A clip key that overrides bones of a pose keeps that pose's loads, so the string tension (360 N along the strings, 105° plus the guitar's angle) stayed at the direction of the pose before while the guitar had already turned by up to 37.5°: a couple of up to 140 N·m that no hand, strap or foot carries in reality. Each such key becomes a key pose with the bones of the old override and the string tension along its own strings. */
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

type Text = { en: string; de: string };
type Load = { id: string; fxN: number; fyN: number } & Record<string, unknown>;
type Pose = { id: string; title: Text; description: Text; key?: boolean; bones: Record<string, Record<string, number>>; ground: string; contacts: string[]; thermal: unknown; loads: Load[] };
type Key = { t: number; pose: string; ease: string; bones?: Record<string, Record<string, number>> };

const path = resolve(process.argv[2]!);
const write = process.argv.includes("--write");
const source = readFileSync(path, "utf8");
const document = JSON.parse(source) as { asset: { poses: Pose[]; clips: { id: string; keys: Key[] }[] } };
if (JSON.stringify(document, null, 1) !== source.trimEnd()) throw new Error("the document does not round-trip byte for byte");
const { poses, clips } = document.asset;
const clip = clips.find((candidate) => candidate.id === "carry")!;
const poseOf = (id: string): Pose => poses.find((pose) => pose.id === id)!;
const ORDER = ["guitar-slide-x", "guitar-slide-y", "guitar", "bag-slide-x", "bag-slide-y", "bag", "bag-lid"];
const TENSION_N = 360;
const STRINGS_DEG = 105;
const seven = (value: number): number => Number(value.toPrecision(7));

const AUTHORED: readonly { t: number; id: string; contactsOf: string; title: Text; description: Text }[] = [
  { t: 3.75, id: "guitar-turning", contactsOf: "guitar-lifted", title: { en: "Guitar turning face-up", de: "Gitarre dreht sich mit der Decke nach oben" }, description: { en: "Key of the carry clip: half-way between the stand and the bag both hands turn the lifted guitar face-up.", de: "Schlüssel des Trageclips: Auf halbem Weg zwischen Ständer und Tasche drehen beide Hände die angehobene Gitarre mit der Decke nach oben." } },
  { t: 8.25, id: "bag-tipping", contactsOf: "bag-tipped", title: { en: "Gig bag tipping up", de: "Gigbag kippt auf" }, description: { en: "Key of the carry clip: half-way up, the closed bag turns about its tail edge under the hand at the head end.", de: "Schlüssel des Trageclips: Auf halbem Weg dreht sich die geschlossene Tasche unter der Hand am Kopfende um ihre Bodenkante." } },
  { t: 10.05, id: "bag-rising", contactsOf: "carried", title: { en: "Gig bag rising to the shoulders", de: "Gigbag steigt zu den Schultern" }, description: { en: "Key of the carry clip: half-way up, the bag hangs from the straps and swings upright against the back.", de: "Schlüssel des Trageclips: Auf halbem Weg hängt die Tasche an den Gurten und schwingt aufrecht an den Rücken." } },
];

for (const authored of AUTHORED) {
  const key = clip.keys.find((candidate) => candidate.t === authored.t)!;
  if (key.bones === undefined) throw new Error(`key at ${authored.t} s carries no override: already authored`);
  const base = poseOf(key.pose);
  const merged: Record<string, Record<string, number>> = {};
  for (const bone of ORDER) {
    const value = { ...(base.bones[bone] ?? {}), ...(key.bones[bone] ?? {}) };
    if (Object.keys(value).length > 0) merged[bone] = value;
  }
  const direction = ((STRINGS_DEG + (merged["guitar"]?.["angleDeg"] ?? 0)) * Math.PI) / 180;
  const fx = seven(TENSION_N * Math.cos(direction));
  const fy = seven(TENSION_N * Math.sin(direction));
  const pose: Pose = {
    id: authored.id,
    title: authored.title,
    description: authored.description,
    key: true,
    bones: merged,
    ground: base.ground,
    contacts: [...poseOf(authored.contactsOf).contacts],
    thermal: structuredClone(base.thermal),
    loads: base.loads.map((load) => ({ ...structuredClone(load), fxN: load.id === "string-tension-bridge" ? fx : -fx, fyN: load.id === "string-tension-bridge" ? fy : -fy })),
  };
  console.log(`${authored.t} s ${authored.id}: bones ${JSON.stringify(merged)} tension ${fx}, ${fy} N; contacts ${pose.contacts.slice(8).join(", ")}`);
  poses.splice(poses.indexOf(base) + 1, 0, pose);
  key.pose = authored.id;
  delete key.bones;
}
for (const pose of poses) for (const load of pose.loads.filter((candidate) => candidate.id === "string-tension-bridge")) console.log(`${pose.id}: guitar ${pose.bones["guitar"]?.["angleDeg"] ?? 0}°, tension at ${((Math.atan2(load.fyN, load.fxN) * 180) / Math.PI).toFixed(3)}°, ${Math.hypot(load.fxN, load.fyN).toFixed(3)} N`);
if (write) {
  if (readFileSync(path, "utf8") !== source) throw new Error("the document changed while it was authored: run again");
  writeFileSync(path, JSON.stringify(document, null, 1) + source.slice(source.trimEnd().length));
  console.log(`written ${path}`);
}
