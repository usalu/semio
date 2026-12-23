/** ⏱️ Event loop turns and time to decode one layer's base64 image for the eyedropper, stroke sources and transform previews. */
const source = await import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/📥️source/🟦️.ts");
const encoded = Buffer.alloc(6_481_771, 7).toString("base64");
let timers = 0, messages = 0;
const nativeTimeout = globalThis.setTimeout, NativeChannel = globalThis.MessageChannel;
globalThis.setTimeout = ((handler: () => void, delay?: number) => { timers++; return nativeTimeout(handler, delay); }) as typeof setTimeout;
globalThis.MessageChannel = class extends NativeChannel { constructor() { super(); messages++; } };
const start = performance.now();
const bytes = await source.preparePixelSourceBytes(encoded);
console.log(`decode ${bytes.length} bytes: ${(performance.now() - start).toFixed(1)} ms, ${timers} timer turns, ${messages} message turns`);
process.exit(0);
