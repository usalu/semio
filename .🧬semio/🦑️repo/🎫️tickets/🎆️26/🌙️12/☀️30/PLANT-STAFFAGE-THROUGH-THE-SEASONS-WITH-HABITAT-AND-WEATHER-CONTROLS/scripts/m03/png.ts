/** 🖼️ Rasterises an SVG with `sharp`: `node png.ts <in.svg> <out.png> [width]`. */
import { readFileSync } from "node:fs";
const { default: sharp } = (await import("sharp")) as { default: (input: Buffer, options: object) => { resize(width: number): { png(): { toFile(path: string): Promise<unknown> } } } };
await sharp(readFileSync(process.argv[2]!), { density: 96, limitInputPixels: false }).resize(Number(process.argv[4] ?? 1600)).png().toFile(process.argv[3]!);
