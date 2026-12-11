import Ajv from 'ajv';
import { readFile } from 'node:fs/promises';

const validFlow = new Ajv({ strict: false }).compile({
  type: 'object',
  required: ['supplyM3H', 'extractM3H', 'source'],
  properties: {
    supplyM3H: { anyOf: [{ type: 'number', minimum: 0 }, { type: 'null' }] },
    extractM3H: { anyOf: [{ type: 'number', minimum: 0 }, { type: 'null' }] },
    source: { enum: ['calculated', 'measured', 'documented'] },
  },
  anyOf: [{ properties: { supplyM3H: { type: 'number' } } }, { properties: { extractM3H: { type: 'number' } } }],
});

export async function verifyFlowCases(file = new URL('./din16798-inspection-flow-cases.json', import.meta.url)) {
  const { cases } = JSON.parse(await readFile(file, 'utf8'));
  for (const item of cases) {
    const actual = validFlow(item) ? 'info' : 'unverified';
    if (actual !== item.expected) throw new Error(`${item.id}: expected ${item.expected}, got ${actual}`);
  }
  return cases.length;
}
