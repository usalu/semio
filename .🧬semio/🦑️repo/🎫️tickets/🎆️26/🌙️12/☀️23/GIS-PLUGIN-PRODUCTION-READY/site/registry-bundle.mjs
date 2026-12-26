import { resolve, join, dirname, isAbsolute } from 'node:path';
import { copyFile, mkdir } from 'node:fs/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { confinedOutput } from './registry-output.mjs';

const [workspace, state, variant, output] = process.argv.slice(2);
if (!workspace || !state || !output || !['gis2d', 'gis3d'].includes(variant)) throw new Error('Usage: registry-bundle.mjs <workspace> <state> <gis2d|gis3d> <output>');
const target = await confinedOutput(fileURLToPath(new URL('./🗑️generated', import.meta.url)), output);
const root = resolve(workspace);
const builder = join(root, '✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🏗️builder/🌐️vite');
Object.assign(process.env, { SEMIO_WORKSPACE_ROOT: root, SEMIO_MACHINE_STATE_DIRECTORY: resolve(state), SEMIO_PLUGIN_CATALOG: join(root, '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'), SEMIO_VITE_CACHE_DIRECTORY: join(resolve(state), 'b/p/m/vite-static'), SEMIO_RENDERER: 'react', SEMIO_STATIC_SITE: '1', SEMIO_ASSET_SERVE_MODE: 'bundle', SEMIO_BUILD_MODE: 'release', SEMIO_PLUGIN: variant, SEMIO_LANGUAGE: 'en', BUN_RUNTIME_TRANSPILER_CACHE_PATH: '0' });
process.chdir(join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev'));
const { build } = await import(pathToFileURL(join(root, 'node_modules/vite/dist/node/index.js')).href);
await build({ configFile: join(builder, variant === 'gis2d' ? '🗺️map.ts' : '🏔️terrain.ts'), configLoader: 'native', base: '/', mode: 'release', build: { outDir: target, emptyOutDir: true } });
const { runtimeAssetStageTrees } = await import(pathToFileURL(join(root, '🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts')).href);
for (const tree of runtimeAssetStageTrees(target, 'release')) for (const file of tree.files) {
  const fileTarget = join(target, tree.destination, file.name);
  await mkdir(dirname(fileTarget), { recursive: true });
  await copyFile(isAbsolute(file.source) ? file.source : join(root, file.source), fileTarget);
}
