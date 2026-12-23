/** 📏️ Host-side cost of a raster assets lane with 20 layers of 1500×1500: inline `data` against content references. */
import { randomBytes } from "node:crypto";
import sharp from "sharp";
import { parsePaint2dAssets, paint2dImageReferences, resolvePaint2dAssets } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🖼️images/🟦️.ts";
import { SceneContentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/🧊️content/🟦️.ts";
import { WINDOW_RESOURCE, windowResourceOwner, windowResourceTextDigest } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🟦️.ts";

const SIDE = 1500, LAYERS = 20, PUBLICATION = 384 * 1024, MiB = 1024 * 1024;
const encoder = new TextEncoder();

const bigintDigest = (text: string) => {
  let hash = 0xcbf29ce484222325n;
  for (const byte of encoder.encode(text)) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  return hash.toString(16).padStart(16, "0");
};
const time = (work: () => void) => {
  const start = performance.now();
  work();
  return performance.now() - start;
};

async function picture(seed: number): Promise<string> {
  const pixels = Buffer.alloc(SIDE * SIDE * 4, 255);
  const noise = randomBytes(SIDE * SIDE);
  for (let at = 0; at < SIDE * SIDE; at++) {
    const x = at % SIDE, y = Math.floor(at / SIDE), grain = noise[at]! & 3;
    pixels[at * 4] = ((x >> 3) + seed * 11 + grain) & 255;
    pixels[at * 4 + 1] = ((y >> 3) + grain) & 255;
    pixels[at * 4 + 2] = (((x + y) >> 4) + grain) & 255;
  }
  return (await sharp(pixels, { raw: { width: SIDE, height: SIDE, channels: 4 } }).png().toBuffer()).toString("base64");
}

const images = await Promise.all(Array.from({ length: LAYERS }, async (_, index) => {
  const data = await picture(index);
  const text = JSON.stringify(data);
  const parts: string[] = [];
  for (let at = 0; at < text.length; at += WINDOW_RESOURCE.maximumBytes) parts.push(text.slice(at, at + WINDOW_RESOURCE.maximumBytes));
  return { id: `layer-${index}`, digest: `digest-${index}`, data, parts, content: parts.map((part) => `${windowResourceTextDigest([part])}.${part.length}`).join("+") };
}));
const lane = (member: "data" | "content", moved = 0) => `{${images.map((image, index) => `${JSON.stringify(image.id)}:{"digest":"${image.digest}${index === 0 ? moved || "" : ""}","mime":"image/png","width":${SIDE},"height":${SIDE},"${member}":"${image[member]}"}`).join(",")}}`;

const inline = lane("data"), referenced = lane("content");
const base64 = images.reduce((total, image) => total + image.data.length, 0);
console.log(`images: ${LAYERS} × ${SIDE}×${SIDE}, base64 ${(base64 / MiB).toFixed(1)} MiB`);
console.log(`assets lane per render: inline ${inline.length} bytes (${(inline.length / MiB).toFixed(1)} MiB), references ${referenced.length} bytes`);

console.log(`before (inline, bigint lane hash): hash ${time(() => bigintDigest(inline)).toFixed(0)} ms, parse ${time(() => parsePaint2dAssets(inline)).toFixed(1)} ms`);
console.log(`inline with the new lane hash: hash ${time(() => windowResourceTextDigest([inline])).toFixed(0)} ms`);

const held = new Map(images.map((image) => [image.digest, image.data]));
let resolved = "";
console.log(`after (references, every image cached): hash ${time(() => windowResourceTextDigest([referenced])).toFixed(3)} ms, parse ${time(() => parsePaint2dAssets(referenced)).toFixed(3)} ms, resolve ${time(() => { resolved = resolvePaint2dAssets(referenced, (digest) => held.get(digest)); }).toFixed(3)} ms, parse resolved ${time(() => parsePaint2dAssets(resolved)).toFixed(3)} ms`);
console.log(`after, unchanged lane again (moved layer): ${time(() => { paint2dImageReferences(referenced); resolvePaint2dAssets(referenced, (digest) => held.get(digest)); }).toFixed(3)} ms, 0 image bytes`);
const painted = lane("content", 1);
held.set("digest-01", images[0]!.data);
console.log(`after a stroke on one layer: resolve ${time(() => { resolved = resolvePaint2dAssets(painted, (digest) => held.get(digest)); }).toFixed(3)} ms, ${images[0]!.content.split("+").reduce((total, key) => total + Number(key.split(".")[1]), 0)} image bytes, ${Math.ceil(images[0]!.data.length / PUBLICATION)} publications`);

const store = new SceneContentStore("window", "surface");
const owner = windowResourceOwner("window", `surface/${WINDOW_RESOURCE.contentBodyKey}`);
const texts = new Map(images.flatMap((image) => image.parts.map((part, index) => [`${WINDOW_RESOURCE.prefix}${owner}.${image.content.split("+")[index]}`, part] as const)));
store.want(images.map((image) => image.content));
let rounds = 0, cost = 0, worst = 0;
for (;;) {
  let requests: ReturnType<typeof store.batch> = [];
  const before = time(() => { requests = store.batch(); });
  if (requests.length === 0) break;
  let carrier = "", payload = 0;
  for (const { key, page } of requests) {
    const text = texts.get(key)!;
    for (let index = page; index <= Math.ceil(text.length / WINDOW_RESOURCE.pageBytes); index++) {
      const slice = text.slice((index - 1) * WINDOW_RESOURCE.pageBytes, index * WINDOW_RESOURCE.pageBytes);
      if (carrier && payload + slice.length > PUBLICATION) break;
      payload += slice.length;
      carrier += `${key}.${index} ${slice.length}\n${slice}`;
    }
  }
  const spent = before + time(() => store.accept(carrier));
  cost += spent;
  worst = Math.max(worst, spent);
  rounds++;
}
console.log(`first load: ${rounds} publications for one surface, host content work ${cost.toFixed(0)} ms in all (worst turn ${worst.toFixed(1)} ms), all held: ${store.holds(images.map((image) => image.content))}`);
for (const perRound of [10, 25, 50]) console.log(`first load wall clock at ${perRound} ms guest+transfer per publication: ≈ ${((cost + rounds * perRound) / 1000).toFixed(1)} s`);
