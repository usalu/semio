import { Database } from 'bun:sqlite';
import { readFile } from 'node:fs/promises';
import Ajv from 'ajv';

const read = async (name) => JSON.parse(await readFile(new URL(name, import.meta.url), 'utf8'));
const schema = await read('./ink-insert-target.schema.json');
const fixture = await read('./🧫️ink-insert-target.json');
const validate = new Ajv({ allErrors: true }).compile(schema);
if (!validate(fixture)) throw new Error(JSON.stringify(validate.errors));
if (validate({ ...fixture, unexpected: true })) throw new Error('schema accepted unknown property');
const db = new Database(':memory:');
const query = db.query(`
WITH input AS (SELECT json(?1) j), matching AS (
  SELECT p.value block FROM input, json_each(j, '$.projected') p
  WHERE json_extract(p.value, '$.id') = json_extract(j, '$.receipt.blockId')
), decision AS (
 SELECT CASE
 WHEN json_extract(j,'$.current.live') = 0 OR json_extract(j,'$.current.expired') = 1 OR json_extract(j,'$.current.cancelled') = 1
 OR json_extract(j,'$.request.selectionEpoch') IS NOT json_extract(j,'$.current.selectionEpoch')
 OR json_extract(j,'$.request.scope.document') IS NOT json_extract(j,'$.current.scope.document')
 OR json_extract(j,'$.request.scope.window') IS NOT json_extract(j,'$.current.scope.window')
 OR json_extract(j,'$.request.scope.generation') IS NOT json_extract(j,'$.current.scope.generation') THEN 'cancel'
 WHEN json_type(j,'$.receipt') = 'null' OR json_extract(j,'$.receipt.authority') IS NOT 'actor'
 OR json_extract(j,'$.request.ticket') IS NOT json_extract(j,'$.receipt.ticket')
 OR json_extract(j,'$.request.scope.document') IS NOT json_extract(j,'$.receipt.scope.document')
 OR json_extract(j,'$.request.scope.window') IS NOT json_extract(j,'$.receipt.scope.window')
 OR json_extract(j,'$.request.scope.generation') IS NOT json_extract(j,'$.receipt.scope.generation') THEN 'wait'
 WHEN json_extract(j,'$.receipt.status') IS NOT 'applied' OR json_extract(j,'$.receipt.operation') IS NULL OR json_extract(j,'$.receipt.blockId') IS NULL THEN 'cancel'
 WHEN (SELECT count(*) FROM matching) = 0 THEN 'wait'
 WHEN (SELECT count(*) FROM matching) != 1
 OR (SELECT json_extract(block,'$.createdBy') FROM matching) IS NOT json_extract(j,'$.receipt.operation')
 OR (SELECT json_extract(block,'$.interactionId') FROM matching) IS NOT ('note-play-block:' || json_extract(j,'$.receipt.blockId')) THEN 'cancel'
 ELSE 'select' END decision FROM input
)
SELECT decision, CASE WHEN decision='select' THEN json_extract(j,'$.receipt.blockId') END blockId,
CASE WHEN decision='select' THEN (SELECT json_extract(block,'$.interactionId') FROM matching) END interactionId,
CASE WHEN decision='select' AND (SELECT json_extract(block,'$.kind') FROM matching)='text' THEN 1 ELSE 0 END openEditor
FROM input, decision`);
for (const test of fixture.cases) {
 const got = query.get(JSON.stringify(test));
 got.openEditor = Boolean(got.openEditor);
 if (JSON.stringify(got) !== JSON.stringify(test.expected)) throw new Error(test.name + ': ' + JSON.stringify(got));
}
console.log('Schema and SQLite oracle passed ' + fixture.cases.length + ' proposed acceptance cases.');
