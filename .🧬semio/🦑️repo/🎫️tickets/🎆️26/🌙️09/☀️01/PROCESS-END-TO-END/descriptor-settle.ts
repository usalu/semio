import { readFileSync } from 'node:fs';
import { isAbsolute, join, relative, sep } from 'node:path';
import { componentStageTargetV1, settleComponentDescriptorV1, canonicalDescriptorDiffV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts';
import { verifySemanticDescriptorPairBytesV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts';

const [snapshot, directory, manifest, mode, ...extra] = process.argv.slice(2);
if (!snapshot || !directory || !manifest || !isAbsolute(snapshot) || !isAbsolute(directory) || extra.length || (mode !== undefined && mode !== '--write')) {
  throw Error('Expected absolute source snapshot and stage directory, a workspace manifest, and optional --write');
}
const root = process.cwd();
const target = componentStageTargetV1(root, manifest);
const owner = relative(root, target.manifestPath).split(sep).join('/');
const receipt = JSON.parse(readFileSync(join(directory, '.semio-artifact.json'), 'utf8'));
if (receipt.version !== 1 || receipt.owner !== owner || !receipt.files.includes('component.wasm')) throw Error(`Artifact owner mismatch ${manifest}`);
const emission = { jsonBytes: readFileSync(join(directory, '🔣️.json')), packBytes: readFileSync(join(directory, '🛂️.descriptor.semio')) };
const pair = verifySemanticDescriptorPairBytesV1(emission.jsonBytes, emission.packBytes);
if (pair.pluginId !== target.pluginId || pair.packageId !== target.packageId || pair.role !== target.role) throw Error(`Identity mismatch ${manifest}`);
const files = [['🔣️.json', emission.jsonBytes], ['🛂️.descriptor.semio', emission.packBytes]] as const;
for (const [name, emitted] of files) {
  const path = join(target.ownerRoot, name);
  const live = readFileSync(path);
  if (!live.equals(emitted) && !live.equals(readFileSync(join(snapshot, relative(root, path))))) {
    throw Error(`Live descriptor changed since snapshot ${path}`);
  }
}
const old = JSON.parse(readFileSync(join(target.ownerRoot, '🔣️.json'), 'utf8'));
const differences = canonicalDescriptorDiffV1(old, JSON.parse(emission.jsonBytes.toString('utf8')));
console.log(JSON.stringify({ pluginId: pair.pluginId, semanticSha256: pair.semanticSha256, differences }));
if (mode === '--write') {
  settleComponentDescriptorV1(root, target, { profile: 'prototype', directory }, emission, 'write');
  for (const [name, bytes] of files) {
    if (!readFileSync(join(target.ownerRoot, name)).equals(bytes)) throw Error(`Write verification failed for ${name}`);
  }
}
