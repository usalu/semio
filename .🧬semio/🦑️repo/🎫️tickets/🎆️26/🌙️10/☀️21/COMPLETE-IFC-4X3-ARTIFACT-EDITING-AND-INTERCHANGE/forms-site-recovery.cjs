const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
const { spawnSync } = require('child_process');
const Ajv = require('ajv');

const root = process.cwd();
const energy = process.argv.includes('--energy');
const base = energy ? '✏️s/🧑‍💻dev/🎭️variants/🔋️energy' : '✏️s/🧑‍💻dev/🎭️variants/📋️forms';
const schema = JSON.parse(fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json'));
const contributionPath = `${base}/🧬️schema/🔣️.json`;
const contribution = JSON.parse(fs.readFileSync(contributionPath));
const descriptor = energy ? {
  version: 1,
  title: { en: 'Building energy', de: 'Gebäudeenergie' },
  purpose: { en: 'Explore building energy models.', de: 'Gebäudeenergiemodelle erkunden.' },
  icon: 'energy.svg',
  budgetBytes: 300000000,
  editors: [{ variant: 'energy', name: { en: 'Energy model', de: 'Energiemodell' }, purpose: { en: 'Inspect building energy inputs and results.', de: 'Eingaben und Ergebnisse zur Gebäudeenergie prüfen.' }, picture: 'energy.svg' }],
} : {
  version: 1,
  title: { en: 'Forms', de: 'Formulare' },
  purpose: { en: 'Create forms and collect responses.', de: 'Formulare erstellen und Antworten erfassen.' },
  icon: 'forms.svg',
  budgetBytes: 300000000,
  staticLocalStorage: true,
  editors: [{ variant: 'forms', name: { en: 'Form editor', de: 'Formulareditor' }, purpose: { en: 'Design and fill in forms.', de: 'Formulare gestalten und ausfüllen.' }, picture: 'forms.svg' }],
};
const svg = energy ? '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M10 55V25L32 9l22 16v30H10zM25 55V36h14v19M20 27h7m10 0h7" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>\n' : '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="10" y="6" width="44" height="52" rx="4" fill="none" stroke="currentColor" stroke-width="3"/><path d="M19 19h5v5h-5zM29 21h16M19 30h5v5h-5zM29 32h16M19 41h5v5h-5zM29 43h16" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>\n';
const target = path.join(root, base, '🌐️site');
const validate = new Ajv({ allErrors: true, strict: false }).compile(schema);
if (!validate(descriptor)) throw Error(JSON.stringify(validate.errors));
if (contribution.site !== `${base}/🌐️site/🔣️.json` || contribution.ownerRoot !== base) throw Error('Contribution changed');
for (const key of ['viteConfig', 'browserEntry', ...(contribution.releaseViteConfig ? ['releaseViteConfig'] : [])]) if (!fs.statSync(contribution[key]).isFile()) throw Error(`Missing ${key}`);
if (fs.existsSync(target)) throw Error('Destination already exists');
if (!/^<svg xmlns="http:\/\/www\.w3\.org\/2000\/svg"[\s\S]*<\/svg>\n$/.test(svg)) throw Error('Invalid SVG envelope');
const xml = spawnSync('python3', ['-I', '-c', 'import sys,xml.etree.ElementTree as E; r=E.fromstring(sys.stdin.read()); assert r.tag == "{http://www.w3.org/2000/svg}svg"'], { input: svg, encoding: 'utf8' });
if (xml.status !== 0) throw Error(`Invalid SVG: ${xml.stderr}`);
const files = { [descriptor.icon]: svg, '🔣️.json': JSON.stringify(descriptor, null, 2) + '\n' };
const hashes = Object.fromEntries(Object.entries(files).map(([name, value]) => [name, crypto.createHash('sha256').update(value).digest('hex')]));
if (process.argv.includes('--publish')) {
  fs.mkdirSync(target);
  try {
    for (const [name, value] of Object.entries(files)) fs.writeFileSync(path.join(target, name), value, { flag: 'wx' });
  } catch (error) {
    for (const [name, value] of Object.entries(files)) {
      const file = path.join(target, name);
      try { if (fs.readFileSync(file, 'utf8') === value) fs.unlinkSync(file); } catch {}
    }
    try { fs.rmdirSync(target); } catch {}
    throw error;
  }
}
console.log(JSON.stringify({ publish: process.argv.includes('--publish'), contribution: contributionPath, hashes, references: [descriptor.icon, ...descriptor.editors.map((editor) => editor.picture)] }));
