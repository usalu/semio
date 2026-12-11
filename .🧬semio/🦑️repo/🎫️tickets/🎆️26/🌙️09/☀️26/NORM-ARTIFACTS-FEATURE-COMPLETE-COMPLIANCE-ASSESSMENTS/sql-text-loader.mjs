import { readFile } from 'node:fs/promises';
export async function load(url, context, nextLoad) {
  if (new URL(url).pathname.endsWith('.sql')) return { format: 'module', shortCircuit: true, source: `export default ${JSON.stringify(await readFile(new URL(url), 'utf8'))};` };
  return nextLoad(url, context);
}
