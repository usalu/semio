/** 🚪 Authors the drawings of the sectional garage door (the plans of 1:50 to 1:200, every view of 1:100 and 1:200) so that all three views show the same parts as the body of the scale in every pose (closed, half open, open): the jamb, flag and bearing brackets and the ceiling feet that the open leaf no longer hides (at 1:100 with a 0.18 mm line, since the strip of a bracket beside the track is narrower than the printable 0.2 mm without its ink), the track at its real 30 mm in the 1:100 front view, the finger-guard nose of the panel bars in the 1:200 front view as the section and the plan have it (closed joints on the curve), no anchor bracket in the 1:200 plan (the scale has no such solid) and the wall angles of every plan (flag bracket, bearing plate, anchor bracket) as the closed outline of their 2.5 mm sheet instead of an open stroke. Shapes that 1:50 already draws are taken from there; the decision texts are rewritten in both languages.
 * Usage: `bun garage-door.ts <asset document json in> <asset document json out>`; refuses a document that already carries the edits.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/sectional-garage-door/🔣️.json */
import { readFileSync, writeFileSync } from "node:fs";

type Shape = Record<string, unknown> & { id: string };
type Text = { en: string; de: string };
const [source, target] = process.argv.slice(2) as [string, string];
const text = readFileSync(source, "utf8");
const doc = JSON.parse(text);
const written = (value: unknown): string => `${JSON.stringify(value, null, 2)}\n`;
if (written(doc) !== text) throw new Error("the document is not written the way this script writes it");
const reps = doc.asset.representations as Record<string, { geometry: Record<string, Shape[]>; decisions: Record<string, Text> }>;
const view = (scale: number, name: string): Shape[] => reps[String(scale)]!.geometry[name]!;
const from50 = (name: string, id: string, pen?: number): Shape => {
  const found = view(50, name).find((shape) => shape.id === id);
  if (!found) throw new Error(`1:50 ${name} has no ${id}`);
  return { ...structuredClone(found), ...(pen === undefined ? {} : { penMm: pen }) };
};
const place = (scale: number, name: string, anchor: string, side: "before" | "after", ids: readonly string[], pen?: number): void => {
  const shapes = view(scale, name);
  if (ids.some((id) => shapes.some((shape) => shape.id === id))) throw new Error(`1:${scale} ${name} already draws ${ids.join(", ")}`);
  const at = shapes.findIndex((shape) => shape.id === anchor);
  if (at < 0) throw new Error(`1:${scale} ${name} has no ${anchor}`);
  shapes.splice(at + (side === "after" ? 1 : 0), 0, ...ids.map((id) => from50(name, id, pen)));
};
const sheet = (scale: number, id: string, points: number[][]): void => {
  const angle = view(scale, "plan").find((shape) => shape.id === id);
  if (!angle || angle.closed !== false || angle.filled !== false) throw new Error(`1:${scale} plan ${id} is not the open stroke`);
  Object.assign(angle, { filled: true, closed: true, points });
};
const BRACKETS = ["jamb-bracket-left-0", "jamb-bracket-left-1", "jamb-bracket-left-2", "flag-bracket-left", "bearing-post-left", "bearing-post-right", "jamb-bracket-right-0", "jamb-bracket-right-1", "jamb-bracket-right-2", "flag-bracket-right"];
const JAMBS = ["jamb-bracket-0", "jamb-bracket-1", "jamb-bracket-2"];
const NOSE = [[0, 0.02], [0.5, 0.02], [0.5, 0.03], [0.5375, 0.03], [0.5375, 0.036], [0.52, 0.048], [0.5, 0.052], [0.5, 0.06], [0, 0.06]];

for (const [scale, section, bar, angle] of [[100, undefined, undefined, 0.18], [200, 0.18, 0.15, 0.15]] as const) {
  place(scale, "elevation", "flag-bracket", "before", JAMBS, section ?? angle);
  place(scale, "elevation", "hanger-0", "after", ["ceiling-foot-0"], section);
  place(scale, "elevation", "hanger-1", "after", ["ceiling-foot-1"], section);
  place(scale, "front", "track-left", "before", BRACKETS, angle);
  place(scale, "front", "hanger-left", "after", ["ceiling-foot-left"], bar);
  place(scale, "front", "hanger-right", "after", ["ceiling-foot-right"], bar);
  place(scale, "plan", "brace-left", "after", ["ceiling-foot-left-a", "ceiling-foot-left-b", "brace-foot-left"], bar);
  place(scale, "plan", "brace-right", "after", ["ceiling-foot-right-a", "ceiling-foot-right-b", "brace-foot-right"], bar);
}
place(200, "elevation", "brace", "after", ["brace-foot"], 0.18);

for (const [id, x] of [["track-left", 1.2175], ["track-right", -1.2475]] as const) {
  const track = view(100, "front").find((shape) => shape.id === id)!;
  if (track.w !== 0.038) throw new Error(`1:100 front ${id} is not the 38 mm bar`);
  Object.assign(track, { x, w: 0.03 });
}

const bars = view(200, "front");
for (const id of ["panel-1", "panel-2", "panel-3"]) {
  const at = bars.findIndex((shape) => shape.id === id);
  const { x, y, w, h, kind, solid, ...rest } = bars[at]!;
  if (kind !== "rect" || x !== 0 || y !== 0.02 || w !== 0.5 || h !== 0.04) throw new Error(`1:200 front ${id} is not the plain bar`);
  bars[at] = { ...rest, kind: "poly", points: structuredClone(NOSE), closed: true, ...(solid === undefined ? {} : { solid }) } as Shape;
}
const plan = view(200, "plan");
const anchor = plan.findIndex((shape) => shape.id === "anchor-bracket");
if (anchor < 0) throw new Error("1:200 plan has no anchor-bracket");
plan.splice(anchor, 1);

for (const scale of [50, 100, 200]) {
  for (const [id, reach] of [["flag-bracket", 0.06], ["bearing-flag", 0.13]] as const)
    for (const [side, sign] of [["left", 1], ["right", -1]] as const) sheet(scale, `${id}-${side}`, [[-0.075, sign * 1.205], [-0.075, sign * 1.25], [reach, sign * 1.25], [reach, sign * 1.2475], [-0.0725, sign * 1.2475], [-0.0725, sign * 1.205]]);
  if (scale !== 200) sheet(scale, "anchor-bracket", [[-0.075, -0.5625], [-0.075, -0.5], [0.125, -0.5], [0.125, -0.5025], [-0.0725, -0.5025], [-0.0725, -0.5625]]);
}

const rewrite = (scale: number, key: string, was: Text, now: Text): void => {
  const decisions = reps[String(scale)]!.decisions;
  if (decisions[key]!.en !== was.en || decisions[key]!.de !== was.de) throw new Error(`1:${scale} decision ${key} is not the text this script replaces`);
  decisions[key] = now;
};
rewrite(100, "retained", { en: "Panels at 0.04 x 0.5 m (0.4 mm) with their joint, track band of 0.052 m, rollers 0.046 m, hinges, hangers, drum with index.", de: "Paneele mit 0,04 x 0,5 m (0,4 mm) mit ihrer Fuge, Schienenband 0,052 m, Rollen 0,046 m, Scharniere, Abhänger, Trommel mit Marke." }, { en: "Panels at 0.04 x 0.5 m (0.4 mm) with their joint, track band of 0.052 m, in the front view the track as its real 0.03 m bar, rollers 0.046 m, hinges, the jamb, flag and bearing brackets (0.045 m) in every view, in the section and the front view with a 0.18 mm line that keeps the strip beside the track printable, hangers and brace with their ceiling feet, drum with index.", de: "Paneele mit 0,04 x 0,5 m (0,4 mm) mit ihrer Fuge, Schienenband 0,052 m, in der Vorderansicht die Schiene als ihr realer 0,03-m-Stab, Rollen 0,046 m, Scharniere, die Zargen-, Bogen- und Lagerwinkel (0,045 m) in jeder Ansicht, im Schnitt und in der Vorderansicht mit einer 0,18-mm-Linie, die den Streifen neben der Schiene druckbar hält, Abhänger und Strebe mit ihren Deckenfüßen, Trommel mit Marke." });
rewrite(100, "omitted", { en: "Jamb brackets in the section and all brackets in the front view (hidden behind panel and track but for slivers below 0.2 mm), roller stems (0.011 m), carriers, cable stud, ceiling feet, rib and shadow groove, cable and handle.", de: "Zargenwinkel im Schnitt und alle Winkel in der Vorderansicht (hinter Paneel und Schiene bis auf Streifen unter 0,2 mm verdeckt), Rollenschäfte (0,011 m), Halter, Seilbolzen, Deckenfüße, Sicke und Schattenfuge, Seil und Griff." }, { en: "Roller stems (0.011 m), carriers, cable stud, rib and shadow groove, cable and handle.", de: "Rollenschäfte (0,011 m), Halter, Seilbolzen, Sicke und Schattenfuge, Seil und Griff." });
rewrite(200, "retained", { en: "Panels at the real 0.5 m height and 0.04 m thickness (0.2 mm line), track line 0.26 mm (0.052 m), drum 0.18 m with its index line that shows the winding.", de: "Paneele in der echten Höhe 0,5 m und Dicke 0,04 m (0,2-mm-Linie), Schienenlinie 0,26 mm (0,052 m), Trommel 0,18 m mit Markierungslinie, die das Aufwickeln zeigt." }, { en: "Panels at the real 0.5 m height and 0.04 m thickness (0.2 mm line) with their finger-guard nose in every view, so the joints stay closed on the curve; track line 0.26 mm (0.052 m); the jamb, flag and bearing brackets (0.045 m, 0.23 mm) and the ceiling feet of hangers and brace (0.055 x 0.08 m) in every view, so the open door shows what carries the track; drum 0.18 m with its index line that shows the winding.", de: "Paneele in der echten Höhe 0,5 m und Dicke 0,04 m (0,2-mm-Linie) mit ihrer Fingerschutznase in jeder Ansicht, so bleiben die Fugen im Bogen geschlossen; Schienenlinie 0,26 mm (0,052 m); die Zargen-, Bogen- und Lagerwinkel (0,045 m, 0,23 mm) und die Deckenfüße von Abhängern und Strebe (0,055 x 0,08 m) in jeder Ansicht, so zeigt das offene Tor, was die Schiene trägt; Trommel 0,18 m mit Markierungslinie, die das Aufwickeln zeigt." });
rewrite(200, "omitted", { en: "Ceiling feet, hinge leaves, roller wheels, carriers, cable.", de: "Deckenfüße, Scharnierlaschen, Rollenräder, Halter, Seil." }, { en: "Hinge leaves, roller wheels, carriers, cable, the anchor bracket of the spring.", de: "Scharnierlaschen, Rollenräder, Halter, Seil, der Ankerwinkel der Feder." });

writeFileSync(target, written(doc));
console.log(`sectional-garage-door: ${text.length} -> ${written(doc).length} characters; shapes ${[100, 200].map((scale) => `1:${scale} ${["elevation", "front", "plan"].map((name) => view(scale, name).length).join("/")}`).join(", ")}`);
