import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';

export async function pinnedTextHash(url: URL, lineEndings: 'crlf' | 'lf' = 'crlf'): Promise<string> {
  return createHash('sha256').update((await readFile(url, 'utf8')).replace(/\r?\n/g, lineEndings === 'crlf' ? '\r\n' : '\n')).digest('hex');
}
