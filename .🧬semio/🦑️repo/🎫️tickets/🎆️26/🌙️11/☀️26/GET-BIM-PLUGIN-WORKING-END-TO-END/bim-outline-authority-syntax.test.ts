import { test, expect } from 'bun:test';
import Parser from 'web-tree-sitter';
import { existsSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
const root = join(import.meta.dirname, '🗑️generated');
const cut = '/Users/ueli/.l/3f08/c/11ee309f406c';
await Parser.init();
const parsers = new Map<string, Parser>();
for (const language of ['rust','typescript','tsx']) { const parser = new Parser(); parser.setLanguage(await Parser.Language.load(resolve('node_modules','tree-sitter-wasms','out','tree-sitter-' + language + '.wasm'))); parsers.set(language,parser); }
function errors(parser: Parser, bytes: Buffer) {
  const tree = parser.parse(bytes.toString())!; const found: string[] = [];
  const visit = (n: any) => { if (n.type === 'ERROR' || n.isMissing()) found.push(n.type + ':' + n.text); else for (const c of n.children) if (c.hasError()) visit(c); };
  if (tree.rootNode.hasError()) visit(tree.rootNode); tree.delete(); return found;
}
test('staged syntax introduces no parser errors beyond its exact preimages', () => {
  for (const name of ['bim-outline-config-read-guard.json','bim-outline-presentation-lifecycle-v2.json','bim-outline-config-epoch.json','bim-outline-preview-epoch-v3.json']) {
    const changes = JSON.parse(readFileSync(join(root,name),'utf8')).changes;
    for (const row of changes) {
      const language = row.path.endsWith('.rs') ? 'rust' : row.path.endsWith('.tsx') ? 'tsx' : 'typescript';
      const after = readFileSync(join(root,'sheet-objects',row.after));
      const candidates = [join(root,'sheet-objects',row.before),join(root,'am','06','objects',row.before),join(cut,row.path)];
      const path = candidates.find(path => existsSync(path) && Bun.SHA256.hash(readFileSync(path),'hex') === row.before);
      expect(path, row.path).toBeDefined();
      const before = readFileSync(path!);
      expect(Bun.SHA256.hash(after,'hex')).toBe(row.after);
      expect(errors(parsers.get(language)!,after),row.path).toEqual(errors(parsers.get(language)!,before));
    }
  }
});
