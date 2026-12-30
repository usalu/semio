import { createRequire } from 'node:module';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { verifyWinterReference } from './central-air-reference.mjs';

const require = createRequire(resolve('package.json'));
const math = require('mathjs');
const file = resolve('✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🌰️kernel/🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json');
const fixture = JSON.parse(await readFile(file, 'utf8'));
verifyWinterReference(fixture.steps.find(step => step.name === 'winter heating behind full recovery'), math);
