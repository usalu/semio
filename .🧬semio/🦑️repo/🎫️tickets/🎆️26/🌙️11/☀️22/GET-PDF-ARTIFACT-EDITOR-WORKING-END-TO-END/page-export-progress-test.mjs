import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {acceptsPageExportProgress, readPageExportProgress} from './page-export-progress.mjs';

for (const {name,encoded,accepted} of JSON.parse(readFileSync(process.argv[2], 'utf8'))) {
  let live = true;
  let previous;
  const seen = encoded.map(raw => {
    if (raw === null) live = false;
    const value = live ? readPageExportProgress(Buffer.from(raw, 'hex')) : undefined;
    if (!acceptsPageExportProgress(value, previous)) return false;
    previous = value;
    return true;
  });
  assert.deepEqual(seen, accepted, name);
}
