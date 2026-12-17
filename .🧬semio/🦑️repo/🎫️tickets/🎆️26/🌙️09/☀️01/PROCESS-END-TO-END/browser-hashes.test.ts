import { deriveRun, validateRunMap } from './browser-hashes.ts';
const ids = ['process','process-extension-concrete','process-extension-metal','process-extension-robotic','process-extension-wood'];
const runs = Object.fromEntries(ids.map(id => [id, 'wV1x21D']));
validateRunMap(runs);
for (const bad of [{process:'wV1x21D'}, {...runs, extra:'wV1x21D'}, {...runs, process:'../x'}]) { let failed = false; try { validateRunMap(bad); } catch { failed = true; } if (!failed) throw Error('invalid run map accepted'); }
const options = { runsRoot: '/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/components/runs', sourceRoot: '/Users/ueli/.l/3f08/c/b4a48ffd48e2', sourceDigest: 'b4a48ffd48e287b151ca9fcbfe6467298ab7e4cc295aacdbbb92457ca53d3ccc' };
const result = await deriveRun({...options, id:'process', run:'wV1x21D'});
if (result !== '3526561f85926a20dab38f6a8907de9c00652ff069afbb79df42344e017a1640') throw Error('main artifact digest mismatch');
for (const bad of [{...options, id:'process-extension-metal', run:'wV1x21D'}, {...options, sourceDigest:'f'.repeat(64), id:'process', run:'wV1x21D'}]) { let failed = false; try { await deriveRun(bad); } catch { failed = true; } if (!failed) throw Error('wrong producer/cut accepted'); }
console.log('managed producer hash fixture passed');
