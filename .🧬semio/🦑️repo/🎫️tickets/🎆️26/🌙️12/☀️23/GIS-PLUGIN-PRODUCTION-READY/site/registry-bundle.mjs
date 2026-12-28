import { readFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { confinedOutput, requireBrowserPublications } from './registry-output.mjs';

const [workspace, state, variant, output, option] = process.argv.slice(2);
if (!workspace || !state || !output || !['gis2d', 'gis3d'].includes(variant) || (option && option !== '--check')) throw new Error('Usage: registry-bundle.mjs <workspace> <state> <gis2d|gis3d> <output> [--check]');
const target = await confinedOutput(fileURLToPath(new URL('../🗑️generated/site', import.meta.url)), output);
const root = resolve(workspace);
const owner = join(root, '✏️s/🧑‍💻dev/🎭️variants/🌍️gis');
const contributionName = variant === 'gis2d' ? '🗺️map.json' : '🏔️terrain.json';
const contribution = JSON.parse(await readFile(join(owner, '🧬️schema', contributionName), 'utf8'));
Object.assign(process.env, { SEMIO_WORKSPACE_ROOT: root, SEMIO_MACHINE_STATE_DIRECTORY: resolve(state), SEMIO_PLUGIN_CATALOG: process.env.SEMIO_PLUGIN_CATALOG ?? join(root, '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'), SEMIO_VITE_CACHE_DIRECTORY: join(resolve(state), 'b/p/m/vite-static'), SEMIO_RENDERER: 'react', SEMIO_STATIC_SITE: '1', S_DATA_DIR: process.env.S_DATA_DIR ?? '/@browser', SEMIO_ASSET_SERVE_MODE: 'bundle', SEMIO_BUILD_MODE: 'release', SEMIO_PLUGIN: variant, SEMIO_LANGUAGE: 'en', BUN_RUNTIME_TRANSPILER_CACHE_PATH: '0' });
const fromWorkspace = (path) => import(pathToFileURL(join(root, path)).href);
const [{ distributionArtifactInputsV1, siteEngineEnvironmentV1 }, { frameworkOsViteArtifactPathsV1 }, { repositoryCachePartitionRootDataV1 }] = await Promise.all([
  fromWorkspace('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts'),
  fromWorkspace('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts'),
  fromWorkspace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts'),
]);
const products = repositoryCachePartitionRootDataV1(root, 'products');
const environment = siteEngineEnvironmentV1(contribution, process.env);
process.env.SEMIO_SITE_ENGINES = environment.SEMIO_SITE_ENGINES;
const inputs = distributionArtifactInputsV1(products, 'release', environment, contribution.browserSessionFactories ?? []);
const { canvas } = frameworkOsViteArtifactPathsV1(products, 'release');
await requireBrowserPublications(target, inputs, canvas);
if (option === "--check") {
  console.log(`Managed browser publication preflight passed for ${variant}`);
  process.exit(0);
}
process.chdir(join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev'));
const { build } = await import(pathToFileURL(join(root, 'node_modules/vite/dist/node/index.js')).href);
await build({ configFile: join(root, contribution.viteConfig), configLoader: 'native', base: '/', mode: 'release', build: { outDir: target, emptyOutDir: true } });
