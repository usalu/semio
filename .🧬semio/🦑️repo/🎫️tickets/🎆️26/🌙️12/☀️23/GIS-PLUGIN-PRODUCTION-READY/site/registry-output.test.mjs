import { test, expect } from 'bun:test';
import { mkdtemp, mkdir, rm, symlink } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { confinedOutput } from './registry-output.mjs';

test('only permits descendants without escaping through symlinks', async () => {
  const generated = fileURLToPath(new URL('./🗑️generated', import.meta.url));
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
