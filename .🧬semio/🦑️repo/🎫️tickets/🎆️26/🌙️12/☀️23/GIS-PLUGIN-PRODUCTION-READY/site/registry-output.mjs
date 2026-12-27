import { lstat, realpath } from 'node:fs/promises';
import { isAbsolute, join, relative, resolve, sep } from 'node:path';

export async function confinedOutput(root, output) {
  const base = await realpath(root);
  const target = resolve(output);
  const part = relative(base, target);
  if (!part || part === '..' || part.startsWith('..' + sep) || isAbsolute(part)) throw new Error('Output must be a descendant of the generated directory');
  let current = base;
  for (const component of part.split(sep)) {
    current = join(current, component);
    try {
      if ((await lstat(current)).isSymbolicLink()) throw new Error('Output must not traverse a symbolic link');
    } catch (error) {
      if (error.code === 'ENOENT') break;
      throw error;
    }
  }
  return target;
}

/** 📦️ Preflights browser receipt locations; the Vite artifact reader verifies their custody and bytes. */
export async function requireBrowserPublications(target, requests, canvas) {
  for (const tree of canvas) {
    for (const file of tree.files) {
      const destination = join(target, tree.destination, file.name);
      if (destination.length > 256) throw new Error(`Canvas bundle path exceeds 256 UTF-16 code units: ${destination}`);
    }
  }
  const missing = [];
  for (const { path, owner } of requests) {
    const receipt = join(path, '.semio-artifact.json');
    const entry = await lstat(receipt).catch((error) => {
      if (error.code !== 'ENOENT') throw error;
    });
    if (!entry?.isFile()) missing.push(`${owner}: ${receipt}`);
  }
  if (missing.length) throw new Error(`Missing managed browser publications:\n${missing.join('\n')}`);
}
