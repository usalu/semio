import Ajv from 'ajv';
import { readFile } from 'node:fs/promises';

const fixture = '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/🔣️operating-periods.tsv';
const validate = new Ajv().compile({ type: 'array', minItems: 3, maxItems: 3, items: { type: 'string', pattern: '\\S' } });
const lines = (await readFile(fixture, 'utf8')).trimEnd().split('\n').slice(1);
for (const line of lines) {
  const [id, building, controls, comparison, expected] = line.split('\t');
  const actual = validate([building, controls, comparison]) ? 'info' : 'unverified';
  if (actual !== expected) throw Error(`${id}: ${actual} != ${expected}`);
}
console.log(`${lines.length} operating-period vectors passed Ajv`);
