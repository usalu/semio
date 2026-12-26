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
