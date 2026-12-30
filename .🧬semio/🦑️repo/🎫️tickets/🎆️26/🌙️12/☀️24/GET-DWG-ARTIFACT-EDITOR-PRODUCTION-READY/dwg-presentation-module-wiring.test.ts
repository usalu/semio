import { test, expect } from 'bun:test';
import { dirname, resolve } from 'node:path';
import Parser from 'web-tree-sitter';

const editor = resolve(process.cwd(), '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor');
const support = resolve(editor, '🧰️interaction-support/📦️packages/🦀️rust/🦀️.rs');

test('DWG editor support exposes the actual shared presentation to both consumers', async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(resolve(process.cwd(), 'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
  const source = await Bun.file(support).text();
  const root = parser.parse(source).rootNode;
  expect(root.hasError()).toBe(false);
  const nodes = root.namedChildren;
  const index = nodes.findIndex(node => node.type === 'mod_item' && /^pub\s+mod\s+presentation\s*;/.test(node.text));
  expect(index).toBeGreaterThan(0);
  const attribute = nodes[index - 1];
  expect(attribute.type).toBe('attribute_item');
  const path = attribute.text.match(/^#\[path\s*=\s*"([^"]+)"\]$/)?.[1];
  expect(path).toBeDefined();
  const actual = resolve(dirname(support), path!);
  expect(actual).toBe(resolve(editor, '🎨️presentation/🦀️.rs'));
  const presentation = parser.parse(await Bun.file(actual).text()).rootNode;
  expect(presentation.hasError()).toBe(false);
  for (const name of ['format_number', 'color_text', 'dimension_text', 'lineweight_text', 'linetype_text', 'SAVE_COPY_ACTION']) {
    expect(presentation.namedChildren.some(node => ['function_item', 'const_item'].includes(node.type) && new RegExp(`^pub\\s+(?:fn|const)\\s+${name}\\b`).test(node.text))).toBe(true);
  }
  for (const path of ['📌️panels/🦀️.rs', '🏷️labels/🦀️.rs', '🕹️interaction/🦀️.rs']) {
    expect((await Bun.file(resolve(editor, path)).text())).toContain('semio_s_artifact_stdio_dwg_editor_support::presentation::');
  }
});
