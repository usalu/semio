// 🐍️ Checks the demo-session note fixtures (en, de) against the note schemas, the widget state schemas and the Rust state rules.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../../../../../..');
const require = createRequire(join(root, 'package.json'));
const Ajv = require('ajv');

const NOTE = join(root, '✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note');
const STANDARD = join(NOTE, '🏅️standards/🔖️1/🪆️subsets/✳️any');
const NOTE_SCHEMA = join(STANDARD, '🧬️schema/🔣️.json');
const WIDGETS = join(NOTE, '🔨️modules/🧩️widgets');
const ASSETS = join(STANDARD, '✏️editor/📚️examples/🎬️demo-session/🖼️assets');
const REFS = join(root, '🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference');
const FIXTURES = { en: join(ASSETS, '🔣️sample-en.json'), de: join(ASSETS, '🔣️sample-de.json') };
const DIALECT = { artifactKind: 's.stdio.semio', standard: 'v1', subset: 'text' };
const FRAME_KINDS = ['note.connector', 'note.frame'];
const EN_TOKENS = new Set(['the', 'and', 'to', 'of', 'with', 'you', 'your', 'are', 'is', 'press', 'click', 'select', 'write', 'draw', 'welcome', 'infinite', 'pan', 'place', 'blocks', 'wherever', 'first', 'steps', 'something', 'move', 'align', 'group', 'them', 'becomes', 'from', 'for', 'it', 'this', 'that', 'or', 'be', 'second', 'collect', 'ideas', 'sketch', 'introduction', 'title', 'checklist', 'formula', 'doing', 'done', 'hours', 'week', 'build']);
const SKIP_KEYS = new Set(['id', 'kind', 'widget', 'schema', 'blockId', 'anchor', 'color', 'fill', 'stroke', 'shape', 'dash', 'routing', 'startCap', 'endCap', 'fontWeight', 'align', 'chart', 'tex', 'imageKey', 'mime', 'data', 'state', 'handle', 'childId', 'artifactId', 'artifactKind', 'standard', 'subset', 'dialect', 'target']);

const failures = [];
const fail = (check, message) => failures.push(`${check}: ${message}`);
const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));
const walk = (dir) => readdirSync(dir).flatMap((name) => {
  const path = join(dir, name);
  if (name === '🧪️tests') return [];
  return statSync(path).isDirectory() ? walk(path) : name.endsWith('.json') ? [path] : [];
});

function canonical(value) {
  if (Array.isArray(value)) return `[${value.map(canonical).join(',')}]`;
  if (value !== null && typeof value === 'object') return `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canonical(value[key])}`).join(',')}}`;
  return JSON.stringify(value);
}

function compose(note) {
  for (const block of note.blocks) {
    if (block.kind !== 'text' || block.content || !block.paragraphs) continue;
    const { paragraphs } = block;
    delete block.paragraphs;
    block.content = { handle: { childId: contentId(block.id, paragraphs), target: { artifactId: `${block.id}-text`, dialect: DIALECT } }, paragraphs };
  }
  return note;
}
function contentId(blockId, paragraphs) {
  const digest = createHash('sha256').update(`${blockId}\u001f${JSON.stringify(paragraphs)}`).digest();
  return `note-text-${digest.subarray(0, 8).toString('hex')}`;
}

function flatten(blocks, out = []) {
  for (const block of blocks) {
    out.push(block);
    if (block.kind === 'group') flatten(block.children, out);
  }
  return out;
}

function strings(value, path, out) {
  if (typeof value === 'string') out.push([path, value]);
  else if (Array.isArray(value)) value.forEach((item, index) => strings(item, `${path}[${index}]`, out));
  else if (value && typeof value === 'object') {
    for (const [key, child] of Object.entries(value)) if (!SKIP_KEYS.has(key)) strings(child, `${path}.${key}`, out);
  }
  return out;
}

const ajv = new Ajv({ strict: false, allErrors: true });
let skippedRefs = 0;
for (const file of walk(REFS)) {
  const schema = readJson(file);
  if (!schema.$id) continue;
  try { ajv.addSchema(schema); } catch { skippedRefs += 1; }
}
const validateNote = ajv.compile(readJson(NOTE_SCHEMA));
const widgetDirs = readdirSync(WIDGETS).filter((name) => statSync(join(WIDGETS, name)).isDirectory());
const widgetValidators = new Map();
for (const dir of widgetDirs) {
  const path = join(WIDGETS, dir, '🔣️.json');
  try { statSync(path); } catch { continue; }
  widgetValidators.set(dir.replace(/^[^a-z]+/i, ''), ajv.compile(readJson(path)));
}

const documents = {};
for (const [lang, path] of Object.entries(FIXTURES)) {
  const text = readFileSync(path, 'utf8');
  const document = compose(JSON.parse(text));
  documents[lang] = document;

  if (!validateNote(document)) {
    for (const error of validateNote.errors.slice(0, 8)) fail(`${lang} schema`, `${error.instancePath || '/'} ${error.message}`);
  }

  const blocks = flatten(document.blocks);
  const ids = blocks.map((block) => block.id);
  const seen = new Set();
  for (const id of ids) {
    if (seen.has(id)) fail(`${lang} ids`, `duplicate block id ${id}`);
    seen.add(id);
  }

  for (const block of blocks) {
    if (block.kind === 'text') {
      if (!block.content) { fail(`${lang} text`, `${block.id} has bare paragraphs, the schema needs a composed content`); continue; }
      const expected = contentId(block.id, block.content.paragraphs);
      if (block.content.handle.childId !== expected) fail(`${lang} text`, `${block.id} childId is ${block.content.handle.childId}, expected ${expected}`);
      if (block.content.handle.target.artifactId !== `${block.id}-text` || JSON.stringify(block.content.handle.target.dialect) !== JSON.stringify(DIALECT)) fail(`${lang} text`, `${block.id} target does not match the text child`);
    }
    if (block.kind !== 'widget') continue;
    const kind = block.widget.replace(/^note\./, '');
    const validate = widgetValidators.get(kind);
    if (!validate) { fail(`${lang} widget`, `${block.id} has unknown widget ${block.widget}`); continue; }
    let state;
    try { state = JSON.parse(block.state); } catch { fail(`${lang} state`, `${block.id} is not JSON`); continue; }
    if (canonical(state) !== block.state) fail(`${lang} canonical`, `${block.id} state text is not canonical`);
    if (!validate(state)) for (const error of validate.errors.slice(0, 4)) fail(`${lang} state`, `${block.id} ${error.instancePath || '/'} ${error.message}`);
    if (block.widget === 'note.connector') {
      for (const end of [state.from, state.to]) {
        if (end.blockId !== undefined && !seen.has(end.blockId)) fail(`${lang} connector`, `${block.id} refers to missing block ${end.blockId}`);
      }
    }
  }

  const leaves = blocks.filter((block) => block.kind !== 'group' && !FRAME_KINDS.includes(block.widget));
  for (let i = 0; i < leaves.length; i += 1) {
    for (let j = i + 1; j < leaves.length; j += 1) {
      const a = leaves[i];
      const b = leaves[j];
      if (a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height) fail(`${lang} overlap`, `${a.id} and ${b.id}`);
    }
  }

  if (lang === 'de') {
    for (const block of blocks) {
      for (const [path, value] of strings(block, block.id, [])) {
        for (const token of value.toLowerCase().match(/\p{L}+/gu) ?? []) {
          if (EN_TOKENS.has(token)) fail('de english', `${path} contains English word "${token}"`);
        }
      }
      if (block.kind === 'widget') {
        for (const [path, value] of strings(JSON.parse(block.state), `${block.id}.state`, [])) {
          for (const token of value.toLowerCase().match(/\p{L}+/gu) ?? []) {
            if (EN_TOKENS.has(token)) fail('de english', `${path} contains English word "${token}"`);
          }
        }
      }
    }
  }
}

const geometry = (block) => JSON.stringify([block.kind, block.widget ?? null, block.x, block.y, block.width, block.height, block.rotation ?? 0, block.visible ?? true, block.locked ?? false]);
const enBlocks = new Map(flatten(documents.en.blocks).map((block) => [block.id, block]));
const deBlocks = new Map(flatten(documents.de.blocks).map((block) => [block.id, block]));
for (const [id, block] of enBlocks) {
  if (!deBlocks.has(id)) fail('parity', `${id} missing in de`);
  else if (geometry(block) !== geometry(deBlocks.get(id))) fail('parity', `${id} geometry or kind differs between en and de`);
}
for (const id of deBlocks.keys()) if (!enBlocks.has(id)) fail('parity', `${id} missing in en`);

if (skippedRefs) console.log(`note: ${skippedRefs} framework schema file(s) could not be registered`);
if (failures.length) {
  for (const failure of failures) console.log(`FAIL ${failure}`);
  console.log(`${failures.length} problem(s)`);
  process.exitCode = 1;
} else {
  console.log('OK all checks passed for en and de');
}
