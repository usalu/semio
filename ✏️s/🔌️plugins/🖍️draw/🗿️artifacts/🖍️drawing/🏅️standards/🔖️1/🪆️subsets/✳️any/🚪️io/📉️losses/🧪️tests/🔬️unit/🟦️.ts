/** 🧪️ The shared export-loss rule and fixture, held by the TypeScript twin, with Ajv, Lodash and the erosion of libvips (through sharp) as independent oracles. No TypeScript export command publishes notices; this drives the document-to-sentence functions. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import countBy from "lodash/countBy";
import pick from "lodash/pick";
import some from "lodash/some";
import sumBy from "lodash/sumBy";
import sharp from "sharp";
import uniqBy from "lodash/uniqBy";
import noticeSchema from "../../../../../../../../../../../../../🧰️framework/🔨️modules/⚠️diagnostic/📣️notice/🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import rule from "../../🧾️rule/🔣️.json";
import ruleSchema from "../../🧬️schema/🧾️rule/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import { alphaNotice, documentLosses, EXPORT_NOTICES, exportNotice, exportSentence, layerLosses, nodeNotices, saidCounts, type Counts, type LossLayer } from "../../🟦️";

/** 🔬️ Whether libvips finds a square of the rule's side inside the alpha band: pads the band mask with black and erodes it. sharp 0.34 names the two libvips operations the other way round, so `dilate` is the one that erodes here (a lone pixel leaves nothing). */
async function hasArea(rows: readonly (readonly number[])[]): Promise<boolean> {
  const { minimumAlpha, maximumAlpha, side } = rule.halfTransparentArea;
  const radius = (side - 1) / 2;
  const width = rows[0]!.length + 2 * radius;
  const blank = () => new Array<number>(width).fill(0);
  const edge = Array.from({ length: radius }, blank);
  const mask = [...edge, ...rows.map((row) => blank().fill(0).map((_, x) => (row[x - radius] !== undefined && row[x - radius]! >= minimumAlpha && row[x - radius]! <= maximumAlpha ? 255 : 0))), ...edge];
  const eroded = await sharp(Uint8Array.from(mask.flat()), { raw: { width, height: mask.length, channels: 1 } }).dilate(radius).raw().toBuffer();
  return eroded.includes(255);
}

const sentenceOf = (counts: Counts) => exportSentence(Object.entries(counts).map(([code, count]) => exportNotice(code, count)!));

describe("export losses", () => {
  test("the fixture and the rule match their schemas", () => {
    for (const [shape, value] of [[schema, fixture], [ruleSchema, rule]] as const) {
      const admit = new Ajv({ strict: true }).compile(shape);
      expect(admit(value), JSON.stringify(admit.errors)).toBe(true);
    }
  });
  test("the table is the fixture's, one row per code", () => {
    expect(EXPORT_NOTICES as unknown).toEqual(fixture.rows);
    expect(uniqBy(fixture.rows, "code")).toHaveLength(fixture.rows.length);
  });
  for (const [format, expected] of Object.entries(fixture.facts.said))
    test(`rule: ${format}`, () => {
      const counts: Counts = { ...(fixture.facts.writer as unknown as Counts) };
      for (const layer of fixture.facts.layers) layerLosses(layer, counts);
      for (const node of fixture.facts.nodes) nodeNotices(node, counts);
      expect(saidCounts(format, counts)).toEqual(expected as unknown as Counts);
      expect(saidCounts(format, counts)).toEqual(pick(counts, (rule.formats as Record<string, string[]>)[format]!) as Counts);
    });
  for (const row of fixture.documents)
    test(`document: ${row.name}`, () => {
      expect(documentLosses(row.layers as unknown as LossLayer[], row.format, row.selection)).toEqual(row.said as unknown as Counts);
    });
  for (const row of fixture.sentences)
    test(`sentence: ${row.name}`, () => {
      const notices = (row.counts as [string, number][]).map(([code, count]) => ({ code, params: { count: String(count) }, text: { en: "", de: "" } }));
      expect(exportSentence(notices) ?? null).toEqual(row.expected);
    });
  for (const row of fixture.notices)
    test(`notice: ${row.name}`, () => {
      const notice = exportNotice(row.code, row.count);
      expect(notice ?? null).toEqual(row.expected);
      if (notice) expect(new Ajv({ strict: false }).compile({ $ref: "#/$defs/Notice", $defs: noticeSchema.$defs })(notice)).toBe(true);
    });
  test("a hidden layer and a text are said as the command cases expect", () => {
    for (const row of fixture.command) {
      const counts: Counts = {};
      layerLosses({ visible: false, image: false, gradientOrPatternFill: false, stroked: false }, counts);
      nodeNotices({ text: true, image: false, conic: 0, patterns: 0, blurStarts: false, faded: false, blended: false, softened: false, recoloured: false }, counts);
      if ((row as { filled?: boolean }).filled) counts["drawing.notice.transparencyFilled"] = 1;
      expect(sentenceOf(saidCounts(row.format, counts))?.[row.locale as "en" | "de"] ?? null).toBe(row.message);
    }
  });
  for (const row of fixture.alpha)
    test(`alpha: ${row.name}`, async () => {
      const pixels = row.rows.flat().flatMap((alpha) => [0, 0, 0, alpha]);
      expect<string | null>(alphaNotice(row.format, row.transparent, pixels, row.rows[0]!.length) ?? null).toBe(row.said);
      const lost = row.format === "jpg" ? some(row.rows.flat(), (alpha) => alpha < 255) : row.format === "gif" && (await hasArea(row.rows));
      expect(row.transparent && lost).toBe(row.said !== null);
      if (row.said) expect(saidCounts(row.format, { [`drawing.notice.${row.said}`]: 1 })).toEqual({ [`drawing.notice.${row.said}`]: 1 });
    });
  for (const row of fixture.scenes)
    test(`scene: ${row.name}`, () => {
      type Paint = { kind: string; color?: number[] } | null | undefined;
      type Stroke = { color: number[]; paint?: Paint } | null;
      type Group = { id: string; opacity: number; blendMode: string; effect: { blur: number; shadow: { blur: number } | null } | null };
      const nodes = (row.nodes as unknown as { content: string; fill: Paint; stroke: Stroke; opacity: number; blendMode: string; visible: boolean; groups: Group[] }[]).filter((node) => node.visible);
      const paints = (node: (typeof nodes)[number]): Paint[] => [node.fill, node.stroke?.paint];
      const colours = (node: (typeof nodes)[number]) => [node.fill, node.stroke && (node.stroke.paint ?? { kind: "solid", color: node.stroke.color })].flatMap((paint) => (paint?.kind === "solid" && paint.color![3]! > 0 ? [paint.color!] : []));
      const painted = (kind: string) => sumBy(nodes, (node) => paints(node).filter((paint) => paint?.kind === kind).length);
      const where = (holds: (node: (typeof nodes)[number]) => boolean) => countBy(nodes, holds)["true"] ?? 0;
      const blurred = nodes.map((node) => node.groups.find((group) => group.effect && (group.effect.blur > 0 || (group.effect.shadow?.blur ?? 0) > 0))?.id);
      const counts: Counts = {
        "draw.export.opacity": where((node) => node.opacity < 1 || node.groups.some((group) => group.opacity < 1) || colours(node).some((colour) => colour[3]! < 1)),
        "draw.export.blendMode": where((node) => [node.blendMode, ...node.groups.map((group) => group.blendMode)].some((mode) => mode !== "normal" && !mode.startsWith("mask"))),
        "draw.export.blur": where((node) => node.groups.some((group) => !!group.effect && (group.effect.blur > 0 || !!group.effect.shadow))),
        "draw.export.colour": where((node) => colours(node).some((colour) => !fixture.exactColours.some((exact) => exact.every((channel, at) => channel === colour[at])))),
        "drawing.notice.layerRasterised": blurred.filter((id, at) => id !== undefined && id !== blurred[at - 1]).length,
        "drawing.notice.textOutlined": where((node) => node.content === "glyphs"),
        "drawing.notice.textNeedsFont": where((node) => node.content === "glyphs"),
        "drawing.notice.imageUnsmoothed": where((node) => node.content === "image"),
        "drawing.notice.patternUnsmoothed": painted("pattern"),
        "drawing.notice.conicStepped": painted("conicGradient"),
      };
      expect(saidCounts(row.format, counts)).toEqual(row.said as unknown as Counts);
    });
  test("every code at once, in both languages, fits a download notice", () => {
    const all = sentenceOf(Object.fromEntries(fixture.rows.map((row) => [row.code, 1_000_000])))!;
    expect(new TextEncoder().encode(`${all.en}\n${all.de}`).length).toBeLessThanOrEqual(fixture.maximumBytes);
  });
});
