/** 🧪️ Ticket-local Storybook config: the repo config unchanged, plus the Puzzle core served openly from a ticket folder instead of the official engine slot. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { StorybookConfig } from "@storybook/react-vite";
import base from "../../../../../../../../.storybook/main.ts";
import { managedWasmPackagesVitePluginV1 } from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🕸️wasm/📦️delivery/🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const baseDirectory = resolve(here, "../../../../../../../../.storybook");
const packageRoot = process.env.JS13_PUZZLE_PACKAGE ?? "";
if (packageRoot === "") throw new Error("JS13_PUZZLE_PACKAGE names the Puzzle browser package directory");
const files = ["semio_puzzle.js", "semio_puzzle_bg.wasm", "semio_puzzle.d.ts", "semio_puzzle_bg.wasm.d.ts"];
const rebase = (entry: string): string => (entry.startsWith(".") ? resolve(baseDirectory, entry) : entry);

const config: StorybookConfig = {
  ...base,
  stories: (base.stories as string[]).map(rebase),
  previewAnnotations: [...((base.previewAnnotations as string[] | undefined) ?? []), join(baseDirectory, "preview.tsx")],
  async viteFinal(viteConfig, options) {
    const finished = (await base.viteFinal?.(viteConfig, options)) ?? viteConfig;
    const plugin = managedWasmPackagesVitePluginV1([{ packageName: "@semio-tech/puzzle-wasm", root: packageRoot, entry: join(packageRoot, "semio_puzzle.js"), files, entrypoint: "generated" }]);
    finished.plugins = [plugin, ...(finished.plugins ?? [])];
    finished.server = { ...finished.server, fs: { ...finished.server?.fs, allow: [...(finished.server?.fs?.allow ?? []), packageRoot] } };
    return finished;
  },
};
export default config;
