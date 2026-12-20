import {readFile} from 'node:fs/promises';
import {resolve,dirname} from 'node:path';
import assert from 'node:assert/strict';
const root=process.cwd(),manifest=resolve(root,'🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/Cargo.toml');
const read=async p=>Bun.TOML.parse(await readFile(p,'utf8'));
const source=await read(manifest),name='semio-framework-value-native-decoding-continuation',owner=await read(resolve(dirname(manifest),source.dependencies[name].path,'Cargo.toml')),lock=await read(resolve(root,'Cargo.lock'));
assert.equal(owner.package.name,name);const entries=lock.package.filter(row=>row.name==='semio-os-store-testing-prelude');assert.equal(entries.length,1);assert.equal(entries[0].dependencies.filter(row=>row===name).length,1);assert.equal(lock.package.filter(row=>row.name===name).length,1);console.log('PASS: TOML owner and exact locked dependency edge');
