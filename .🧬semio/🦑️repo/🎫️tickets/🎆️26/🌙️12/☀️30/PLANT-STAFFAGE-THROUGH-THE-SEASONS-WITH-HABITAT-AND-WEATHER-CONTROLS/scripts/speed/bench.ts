/** ⏱️ CPU time of a season change: transform, evaluate, depict and model per plant, medians over the states of the year. */
import { readFileSync, existsSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const T = (await import("node:url")).fileURLToPath(new URL("../..", import.meta.url));
const { evaluate, evaluateDrawing } = await import(`${S}/🔨️modules/🧮️evaluation/🟦️.ts`);
const { defaultDepictionOptions, depict } = await import(`${S}/🔨️modules/🎨️depiction/🟦️.ts`);
const { modelOf } = await import(`${S}/🔨️modules/🧊️volume/🟦️.ts`);
const { seasonedAsset } = await import(`${S}/🔨️modules/🍂️season/🟦️.ts`);
const { drawFigure } = await import(`${S}/🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🏁️drawing/🟦️.ts`);
const { depictionOptions } = await import(`${S}/🎯️targets/⚛️react/🔨️modules/🧮️pipeline/🟦️.ts`);
const { writeSvg } = await import(`${S}/🔨️modules/📤️export/🖼️svg/🟦️.ts`);
const read = (p: string) => JSON.parse(readFileSync(p, "utf8"));
const cpuAsync = async (work: () => Promise<unknown>): Promise<number> => {
  const from = process.cpuUsage();
  await work();
  const used = process.cpuUsage(from);
  return (used.user + used.system) / 1000;
};
const cpu = (work: () => unknown): number => {
  const from = process.cpuUsage();
  work();
  const used = process.cpuUsage(from);
  return (used.user + used.system) / 1000;
};
const median = (v: number[]) => (v.length === 0 ? 0 : [...v].sort((a, b) => a - b)[v.length >> 1]!);
const max = (v: number[]) => Math.max(0, ...v);
const plants = (process.argv[2] ?? "snake-plant,potted-monstera,fiddle-leaf-fig,ivy-on-trellis,common-ash").split(",");
const scale = Number(process.argv[3] ?? 50);
const steps = Number(process.argv[4] ?? 2);
const model = process.argv[5] !== "nomodel";
const viewpoint = (process.argv[6] ?? "elevation") as "elevation" | "front" | "plan";
const out: Record<string, unknown> = {};
for (const id of plants) {
  const asset = read(`${S}/🗂️catalog/🌳️vegetation/${id}/🔣️.json`).asset;
  const own = `${S}/🗂️catalog/🌳️vegetation/${id}/🍂️season/🔣️.json`;
  const path = id === "common-ash" && !existsSync(own) ? `${T}/🗑️generated/kit/ash.json` : own;
  const season = read(path).season;
  const query = { kind: "pose", pose: asset.presentation.defaultPose };
  const selector = { kind: "scale", scale: { denominator: scale } };
  const times: Record<string, number[]> = { transform: [], figure: [], draw: [], model: [] };
  let first: Record<string, number> | undefined;
  let worst = "";
  for (const stage of season.stages)
    for (let i = 0; i < steps; i++) {
      const state = { stage: stage.stage, progress: (i + 0.5) / steps, snow: 0, drought: 0, frost: 0 };
      let made: any;
      const t: Record<string, number> = {};
      const options = depictionOptions({ view: "light-solid", style: "realistic", scale: { denominator: scale }, language: "en", viewpoint, representation: selector });
      t.transform = cpu(() => {
        made = seasonedAsset(asset, season, state);
        void made.volumes[`${scale}`];
        void made.representations[`${scale}`].geometry[viewpoint];
      });
      t.figure = cpu(() => drawFigure(made, options, query));
      t.draw = t.transform + t.figure;
      if (model && made.volumes[`${scale}`].status === "authored") t.model = await cpuAsync(() => modelOf(made, { style: "realistic", scale, view: "light-solid", poses: [query.pose], clips: [], flowGeometry: false }));
      if (first === undefined) first = t;
      else {
        if (t.draw > max(times.draw!)) worst = `${stage.stage}@${state.progress}`;
        for (const [k, v] of Object.entries(t)) times[k]!.push(v);
      }
    }
  const line = Object.entries(times).filter(([, v]) => v.length).map(([k, v]) => `${k} ${median(v).toFixed(0)}/${max(v).toFixed(0)}`).join("  ");
  console.log(`${id.padEnd(20)} first ${Object.entries(first!).map(([k, v]) => `${k} ${v.toFixed(0)}`).join(" ")}\n${"".padEnd(20)} med/max ${line}  worst ${worst}`);
}
