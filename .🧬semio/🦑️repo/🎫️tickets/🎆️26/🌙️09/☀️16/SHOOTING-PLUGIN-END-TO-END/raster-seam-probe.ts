/** 🔬️ Counts seam pixels of a shaded SVG that leave the range of the facet colours around them: no backing, one mean-colour backing, and the built backings. */
import { readFileSync } from "node:fs";
import sharp from "sharp";

const markup = readFileSync(process.argv[2]!, "utf8");
const backing = /<path [^>]*data-role="backing"[^>]*\/>/g;
const bare = markup.replace(backing, "");
const fills = bare.slice(bare.indexOf('<g id="fills"'), bare.includes('<g id="hidden-lines"') ? bare.indexOf('<g id="hidden-lines"') : bare.includes('<g id="visible-lines"') ? bare.indexOf('<g id="visible-lines"') : bare.includes('<g id="outline-lines"') ? bare.indexOf('<g id="outline-lines"') : bare.lastIndexOf("</svg>"));
const root = markup.slice(0, markup.indexOf(">") + 1);
const only = (body: string) => `${root}${body}</svg>`;
const paths = [...fills.matchAll(/<path d="([^"]+)" fill="#([0-9a-f]{6})"/g)];
const loops = (data: string) => data.split("Z").filter(Boolean).map((loop) => [...loop.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((point) => [Number(point[1]), Number(point[2])]));
const weights = paths.map(([, data]) => Math.abs(loops(data!).reduce((sum, loop) => sum + loop.reduce((twice, [x, y], index) => twice + x! * loop[(index + 1) % loop.length]![1]! - loop[(index + 1) % loop.length]![0]! * y!, 0), 0)));
const mean = [0, 2, 4].map((at) => Math.round(paths.reduce((sum, [, , hex], index) => sum + Number.parseInt(hex!.slice(at, at + 2), 16) * weights[index]!, 0) / weights.reduce((a, b) => a + b, 0)).toString(16).padStart(2, "0")).join("");
const meanBacked = fills.replace(/(<g id="fills"[^>]*>)/, `$1<path d="${paths.map((path) => path[1]).join("")}" fill="#${mean}" fill-rule="evenodd"/>`);

async function stray(text: string, scale: number) {
  const render = (value: string, factor: number) => sharp(Buffer.from(value), { density: 72 * factor }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const samples = 4;
  const { data: facets, info: fine } = await render(only(fills).replace("<svg ", '<svg shape-rendering="crispEdges" '), scale * samples);
  const { data, info } = await render(text, scale);
  let inside = 0, count = 0, worst = 0;
  for (let y = 1; y + 1 < info.height; y++) for (let x = 1; x + 1 < info.width; x++) {
    const low = [255, 255, 255], high = [0, 0, 0];
    let painted = true;
    for (let row = (y - 1) * samples; painted && row < (y + 2) * samples; row++) for (let column = (x - 1) * samples; column < (x + 2) * samples; column++) {
      const offset = (row * fine.width + column) * 4;
      if (facets[offset + 3]! < 255) { painted = false; break; }
      for (let channel = 0; channel < 3; channel++) {
        low[channel] = Math.min(low[channel]!, facets[offset + channel]!);
        high[channel] = Math.max(high[channel]!, facets[offset + channel]!);
      }
    }
    if (!painted) continue;
    inside++;
    const offset = (y * info.width + x) * 4;
    const excess = Math.max(...low.map((value, channel) => Math.max(value - data[offset + channel]!, data[offset + channel]! - high[channel]!)), data[offset + 3]! < 253 ? 255 : 0);
    if (excess > 2) count++;
    if (excess > 20 && scale === 1 && text.includes("data-role") && process.env.SEAMS) console.log(x - info.width / 2, y - info.height / 2, excess, data[offset + 3], [...data.subarray(offset, offset + 3)].join(), low.join(), high.join());
    worst = Math.max(worst, excess);
  }
  return { inside, stray: count, worst };
}

for (const scale of [1, 2]) {
  for (const [label, text] of [["no backing", only(fills)], ["one mean backing", only(meanBacked)], ["built backings", only(markup.slice(markup.indexOf('<g id="fills"'), markup.indexOf('<g id="fills"') + fills.length + (markup.length - bare.length)))]] as const) {
    console.log(`${scale}x`, label, JSON.stringify(await stray(text, scale)));
  }
}
console.log("bytes", bare.length, "->", markup.length, "backings", markup.match(backing)?.length ?? 0);
