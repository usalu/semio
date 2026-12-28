import { test, expect } from 'bun:test';
import { mkdtemp, mkdir, rm, symlink, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { confinedOutput, requireBrowserPublications } from './registry-output.mjs';

test('only permits descendants without escaping through symlinks', async () => {
  const generated = fileURLToPath(new URL('../🗑️generated/site', import.meta.url));
  const sandbox = await mkdtemp(join(generated, 'confinement-'));
  try {
    const root = join(sandbox, 'root');
    const outside = join(sandbox, 'outside');
    await mkdir(root);
    await mkdir(outside);
    expect(await confinedOutput(root, join(root, 'nested', 'site'))).toBe(join(root, 'nested', 'site'));
    await expect(confinedOutput(root, root)).rejects.toThrow();
    await expect(confinedOutput(root, join(root, '..', 'outside'))).rejects.toThrow();
    await symlink(outside, join(root, 'link'), process.platform === 'win32' ? 'junction' : 'dir');
    await expect(confinedOutput(root, join(root, 'link', 'site'))).rejects.toThrow();
    await symlink(join(sandbox, 'missing'), join(root, 'broken'), process.platform === 'win32' ? 'junction' : 'dir');
    await expect(confinedOutput(root, join(root, 'broken', 'site'))).rejects.toThrow();
  } finally {
    await rm(sandbox, { recursive: true, force: true });
  }
});

test('preflights managed browser receipts and actual Canvas destinations', async () => {
  const generated = fileURLToPath(new URL('../🗑️generated/site', import.meta.url));
  const sandbox = await mkdtemp(join(generated, 'canvas-'));
  try {
    const target = join(sandbox, 'map');
    const root = join(sandbox, 'asset');
    const tree = { root, owner: 'canvas:runtime-assets', destination: 'renderer-modules/assets', files: [{ name: 'font.bin' }] };
    const request = { path: root, owner: tree.owner };
    await mkdir(root);
    await writeFile(join(root, 'font.bin'), 'source alone cannot admit this tree');
    await expect(requireBrowserPublications(target, [request], [tree])).rejects.toThrow('Missing managed browser publications');
    await writeFile(join(root, '.semio-artifact.json'), '{}');
    await expect(requireBrowserPublications(target, [request], [tree])).resolves.toBeUndefined();
    const overlong = { ...tree, destination: tree.destination + '/' + 's'.repeat(220) };
    await expect(requireBrowserPublications(target, [request], [overlong])).rejects.toThrow('256 UTF-16 code units');
  } finally {
    await rm(sandbox, { recursive: true, force: true });
  }
});
