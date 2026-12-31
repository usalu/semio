/** 🔤️ Subject of caption fit: the owned text widths and the owned wrapping, answered next to PyMuPDF (🐍️.py), which measures the same texts.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🧫️fixtures/🔣️.json — the texts of the scenes, boxes and captions
 */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { textWidthMm } from "../../🔨️modules/📐️units/🟦️.ts";
import type { EvaluationQuery } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { catalogAssetsById } from "../🧰️support/🧊️.ts";
import { liveTexts, type LiveTexts } from "./🧰️live/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️.json", import.meta.url), "utf8")) as LiveTexts;
const ASCII = Array.from({ length: 95 }, (_, i) => String.fromCharCode(32 + i));
const LATIN1 = Array.from({ length: 96 }, (_, i) => String.fromCharCode(160 + i));
const GERMAN = ["Wandhängender Brennwert-Gaskessel", "Größe in °C · Draufsicht µ", "Schnitt A-A · Dunkle Strichzeichnung", "Außenwand überdämmt"];
const SYMBOLS = ["–", "—", "‘", "’", "„", "“", "”", "…", "−", "≈", "€", "•"];
const ANTA_STRINGS = ["Wandhängender Brennwert-Gaskessel", "1:50 · Draufsicht · 12,5 kPa", "Größe in °C · Schnitt A-A µ ± ×", "0123456789 11:11 00:00", "Außenwand überdämmt"];
const both = (strings: readonly string[]) => strings.flatMap((text) => [false, true].map((bold) => ({ text, bold })));
const QUERIES: readonly EvaluationQuery[] = [{ kind: "pose", pose: "supply" }, { kind: "clip", clip: "pendulum-cycle", timeS: 0.5 }, { kind: "transition", from: "off", to: "supply", durationS: 1, timeS: 0.25 }];
const round = (value: number): number => Math.round(value * 1000) / 1000;

async function current(): Promise<LiveTexts> {
  const live = await liveTexts();
  if (JSON.stringify(live) !== JSON.stringify(fixture)) throw new Error("🧫️fixtures/🔣️.json is stale: the owned code produces other texts");
  return live;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "helvetica-widths": { subject: () => ({ projection: both([...ASCII, ...GERMAN]).map((entry) => round(textWidthMm(entry.text, 10, entry.bold, "helvetica"))) }) },
    "anta-widths": { subject: () => ({ projection: both([...ASCII, ...LATIN1, ...SYMBOLS, ...ANTA_STRINGS]).map((entry) => round(textWidthMm(entry.text, 10, entry.bold))) }) },
    "anta-face": {
      subject: async () => {
        const asset = (await catalogAssetsById(["gas-hob"])).get("gas-hob")!;
        const selector = { kind: "scale", scale: { denominator: 100 } } as const;
        const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
        const scene = depict(state, { ...defaultDepictionOptions("realistic", "dark-line", "en", 100, "plan"), representation: selector });
        const families = new Set([...writeSvg(scene).matchAll(/<text [^>]*font-family="([^"]*)"/gu)].map((match) => match[1]!.split(",")[0]));
        return { projection: { families: [...families], antaWider: textWidthMm("2000", 10) > textWidthMm("2000", 10, false, "helvetica") } };
      },
    },
    "query-titles": {
      subject: async () => {
        const asset = (await catalogAssetsById(["decentralised-hrv-fan"])).get("decentralised-hrv-fan")!;
        const selector = { kind: "scale", scale: { denominator: asset.presentation.defaultScale } } as const;
        const footers = QUERIES.flatMap((query) =>
          (["en", "de"] as const).map((language) => {
            const scene = depict(evaluate(asset, query, selector), { ...defaultDepictionOptions("realistic", "dark-line", language, asset.presentation.defaultScale, "plan"), representation: selector });
            const lines = scene.layers.flatMap((layer) => layer.items).flatMap((item) => (item.kind === "text" && /^title:scale(?:~|$)/u.test(item.id) ? [item.text] : []));
            return { kind: query.kind, language, footers: lines.filter((line) => line.startsWith("1:")).length, caption: lines.join(" ").split(" · ").slice(-1)[0] };
          }),
        );
        return { projection: footers };
      },
    },
    "scene-text": {
      subject: async () => {
        const live = await current();
        const outside = live.scene.filter((entry) => {
          const w = textWidthMm(entry.text.text, entry.text.size, entry.text.bold);
          const left = entry.anchor === "start" ? entry.x : entry.anchor === "end" ? entry.x - w : entry.x - w / 2;
          return left < -1e-6 || left + w > entry.width + 1e-6;
        });
        return { projection: { drawn: live.drawn >= 12, outside: outside.map((entry) => entry.name) } };
      },
    },
    "explanation-boxes": {
      subject: async () => {
        const live = await current();
        const overflow = live.boxes.filter((entry) => entry.text.text.includes(" ") && 2 + textWidthMm(entry.text.text, entry.text.size, entry.text.bold) > entry.width - 2 + 1e-6);
        return { projection: { enough: live.boxes.length > 20, overflow: overflow.map((entry) => entry.name) } };
      },
    },
    "sheet-captions": {
      subject: async () => {
        const live = await current();
        return {
          projection: live.captions.map((row) => ({
            cell: row.cell,
            overflow: row.lines.filter((line) => line.includes(" ") && textWidthMm(line, 2.5, false, "helvetica") > row.cell * 1.001),
            joined: row.lines.join(" ") === live.caption,
          })),
        };
      },
    },
  },
});
