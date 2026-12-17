import { realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

export async function installHeldDrawInventory(heldRoot: string): Promise<() => boolean> {
  if (!heldRoot) throw Error("Held Draw source root required");
  const root = process.env.SEMIO_WORKSPACE_ROOT ?? process.cwd();
  const relativeInventory = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
  const live = realpathSync(join(root, relativeInventory));
  const held = resolve(heldRoot, relativeInventory);
  const owned = await Bun.file(held).bytes();
  const source = new TextDecoder("utf-8", { fatal: true }).decode(owned);
  if (!source.includes("export function visitArtifactBytesV1")) throw Error("Held inventory lacks visitor");
  if (Buffer.compare(await Bun.file(live).bytes(), owned) === 0) return () => true;
  let intercepted = false;
  Bun.plugin({ name: "draw-held-inventory", setup(build) {
    build.onLoad({ filter: /📋️inventory\/🟦️\.ts$/ }, async args => {
      if (realpathSync(args.path) !== live) return { contents: await Bun.file(args.path).text(), loader: "ts", resolveDir: dirname(args.path) };
      intercepted = true;
      return { contents: source, loader: "ts", resolveDir: dirname(live) };
    });
  } });
  return () => intercepted;
}
