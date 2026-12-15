/** 🎼️ The string tension is an internal force: the 8 kN on the neck and the 8 kN on the soundboard must lie on one line, or the pair is a couple that no castor can give (it was 0.10 m apart: 798 N·m). Every string runs along the string plane from its tuning pin to its eyelet straight below it, so the neck carries the pull over exactly the reach of the soundboard strip (0.1 to 1.4 m along the soundbox), projected along the strings onto the neck; the intensity keeps the total of 8 kN, and in the played poses the pull is turned with the harp by 18 degrees as before.
 * @see ../declare.ts */
import type { Fix } from "../declare.ts";

const cos = (deg: number): number => Math.cos((deg * Math.PI) / 180), sin = (deg: number): number => Math.sin((deg * Math.PI) / 180);
const round = (value: number): number => Math.round(value * 1e6) / 1e6;

const fix: Fix = (asset) => {
  const bone = (id: string) => asset.rig.bones.find((candidate) => candidate.id === id)!;
  const column = bone("column"), neck = bone("neck"), soundbox = bone("soundbox"), strings = bone("strings");
  const along = strings.angleDeg!, neckDeg = column.angleDeg! + neck.angleDeg!, boxDeg = soundbox.angleDeg!;
  const neckAt = { x: column.x + neck.x * cos(column.angleDeg!), y: column.y + neck.x * sin(column.angleDeg!) };
  const across = (x: number, y: number): number => x * sin(along) - y * cos(along);
  const onNeck = (s: number): number => (across(soundbox.x + s * cos(boxDeg), soundbox.y + s * sin(boxDeg)) - across(neckAt.x, neckAt.y)) / across(cos(neckDeg), sin(neckDeg));
  for (const pose of asset.poses) {
    const loads = pose.loads as { id: string; distributed: { fromM: number; toM: number; wxNPerM: number; wyNPerM: number } }[];
    const onBox = loads.find((load) => load.id === "strings-on-soundboard")!.distributed, pull = loads.find((load) => load.id === "strings-on-neck")!.distributed;
    const total = Math.hypot(onBox.wxNPerM, onBox.wyNPerM) * (onBox.toM - onBox.fromM), turn = Math.atan2(onBox.wxNPerM, onBox.wyNPerM);
    pull.fromM = round(onNeck(onBox.fromM));
    pull.toM = round(onNeck(onBox.toM));
    const w = total / (pull.toM - pull.fromM);
    pull.wxNPerM = round(-w * Math.sin(turn)) + 0;
    pull.wyNPerM = round(-w * Math.cos(turn));
  }
};

export default fix;
