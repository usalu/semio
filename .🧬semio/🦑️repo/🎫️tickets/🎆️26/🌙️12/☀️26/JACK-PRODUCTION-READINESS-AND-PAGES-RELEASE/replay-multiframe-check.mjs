import { readFile } from 'node:fs/promises';
import { execute as model } from './replay-multiframe-model.mjs';
import { execute as oracle } from './replay-multiframe-oracle.mjs';
const { cases } = JSON.parse(await readFile(new URL('./replay-multiframe-vectors.json', import.meta.url), 'utf8'));
const failures = cases.filter(c => JSON.stringify(model(c)) !== JSON.stringify(c.expected) || JSON.stringify(oracle(c)) !== JSON.stringify(c.expected));
if (failures.length) throw Error(failures.map(c => c.id).join(', '));
console.log('candidate lifecycle models: ' + cases.length + ' passed');
