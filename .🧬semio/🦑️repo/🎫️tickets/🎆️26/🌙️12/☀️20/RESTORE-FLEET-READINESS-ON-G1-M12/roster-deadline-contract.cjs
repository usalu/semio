const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const Ajv = require('ajv');
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, 'roster-deadline-contract.cases.json'), 'utf8'));
const root = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/';
const pins = {
  '🩺️why-not-ready/🦀️.rs': 'ffa368d442d00fa5160f527d3afd6567a9e85339d8c52aa182c2b9d3b6498656',
  '⌨️command/🦀️.rs': '55a24091a2a2a3c5a1b32e932a4afd8926a55320c155e8d0bc6b2a6d565efc7c',
  '🩺️why-not-ready/🧪️tests/🦀️.rs': '0cf827b65deae6bf5dba47d596fba0b41303a6cdda177bb401c3244e3125309d',
  '🩺️why-not-ready/🔣️.json': 'ee982c08410e76541936c150dc39b80d615e085f0620e12e4487a1048c2f86d7',
};
for (const [file, hash] of Object.entries(pins)) if (crypto.createHash('sha256').update(fs.readFileSync(root + file)).digest('hex') !== hash) throw Error('source pin mismatch: ' + file);
const source = fs.readFileSync(root + '🩺️why-not-ready/🦀️.rs', 'utf8');
const command = fs.readFileSync(root + '⌨️command/🦀️.rs', 'utf8');
const tests = fs.readFileSync(root + '🩺️why-not-ready/🧪️tests/🦀️.rs', 'utf8');
if (!source.includes('fn roster_deadline_from(schema: &Value) -> Result<Duration, RosterPolicyError>') || !command.includes('Err(error) => return readiness::emit(&[], Some(error.code()), worker, language, json)') || !tests.includes('fn roster_policy_refuses_missing_and_invalid_without_a_fallback()')) throw Error('candidate guards missing');
if (JSON.parse(fs.readFileSync(root + '🩺️why-not-ready/🔣️.json', 'utf8')).policy.roster.deadlineMilliseconds !== 15000) throw Error('authored value drift');
const valid = new Ajv().compile(fixture.schema);
for (const c of fixture.cases) { const result = c.missing ? 'missing' : valid(c.input) ? 'ok' : 'invalid'; if (result !== c.expected) throw Error(c.name); }
console.log(JSON.stringify({cases:fixture.cases.length, fourSourcePins:'matched', candidateGuards:'present', oracle:'Ajv', rustExecuted:false}));
