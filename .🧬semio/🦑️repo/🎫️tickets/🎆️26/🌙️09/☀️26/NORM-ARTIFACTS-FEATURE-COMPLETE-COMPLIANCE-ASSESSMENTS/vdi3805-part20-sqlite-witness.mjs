import { readFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

const fixture = '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part20-corrected-fields.tsv';
const db = new DatabaseSync(':memory:');
db.exec('CREATE TABLE fields (position INTEGER, value TEXT)');
const add = db.prepare('INSERT INTO fields VALUES (?, ?)');
const invalid = db.prepare(`SELECT position FROM fields WHERE value <> '' AND (value GLOB '*[^0-9]*' OR CASE WHEN ? = '710.03' THEN CAST(value AS INTEGER) NOT BETWEEN 0 AND 1 WHEN ? >= 201901 THEN NOT (CAST(value AS INTEGER) BETWEEN 1 AND 9 OR CAST(value AS INTEGER) BETWEEN 100 AND 999) ELSE NOT (CAST(value AS INTEGER) BETWEEN 1 AND 8 OR CAST(value AS INTEGER) BETWEEN 100 AND 999) END) ORDER BY position`);
let count = 0;
for (const line of readFileSync(fixture, 'utf8').trimEnd().split('\n').slice(1)) {
    const [name, family, dateText, countText, edits, expected] = line.split('\t');
    const date = Number(dateText);
    const fields = Array(Number(countText)).fill('');
    fields[0] = family;
    fields[1] = '1';
    for (const edit of edits.split(';').filter(Boolean)) {
        const [position, value] = edit.split('=');
        fields[Number(position) - 1] = value;
    }
    db.exec('DELETE FROM fields');
    const positions = family === '110' && date >= 201705 ? [2] : family === '710.03' && date >= 201901 ? [25, 26] : [];
    for (const position of positions) if (position <= fields.length) add.run(position, fields[position - 1].trim());
    const populated = db.prepare("SELECT count(*) AS n FROM fields WHERE value <> ''").get().n;
    const bad = invalid.all(family, date).map(row => row.position).join(',');
    const actual = !populated ? 'scope' : bad || '-';
    if (actual !== expected) throw new Error(name + ': expected ' + expected + ', got ' + actual);
    count++;
}
console.log('SQLite independently agrees with ' + count + ' fixture cases');
