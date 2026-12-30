import {test, expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';
import {dirname, relative, resolve} from 'node:path';
import cases from './puzzle-2d-workspace.cases.json';

test('Puzzle 2D owners belong to their artifact workspace', async () => {
 const ws = Bun.TOML.parse(await readFile(cases.workspace, 'utf8')) as any;
 const outer = Bun.TOML.parse(await readFile(cases.outer, 'utf8')) as any;
 using db = new Database(':memory:');
 for (const owner of cases.owners) {
  const manifest = Bun.TOML.parse(await readFile(owner.manifest, 'utf8')) as any;
  const member = relative(dirname(cases.workspace), dirname(owner.manifest)).split('\\').join('/');
  const outerMember = relative(dirname(cases.outer), dirname(owner.manifest)).split('\\').join('/');
  expect(manifest.package.name).toBe(owner.name);
  expect(resolve(dirname(owner.manifest), manifest.package.workspace)).toBe(resolve(dirname(cases.workspace)));
  expect(db.query('SELECT ?1 AS member, ?2 AS outside').get(Number(ws.workspace.members.includes(member)), Number(!outer.workspace.members.includes(outerMember)))).toEqual({member:1, outside:1});
 }
});

test('Puzzle 5D geometry is owned only by the 5D workspace', async () => {
 const owner = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/📦️packages/🦀️rust/Cargo.toml';
 const workspace = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.toml';
 const artifact = Bun.TOML.parse(await readFile(workspace, 'utf8')) as any;
 const outer = Bun.TOML.parse(await readFile(cases.outer, 'utf8')) as any;
 const manifest = Bun.TOML.parse(await readFile(owner, 'utf8')) as any;
 expect(resolve(dirname(owner), manifest.package.workspace)).toBe(resolve(dirname(workspace)));
 expect(artifact.workspace.members).toContain(relative(dirname(workspace), dirname(owner)).split('\\').join('/'));
 expect(outer.workspace.members).not.toContain(relative(dirname(cases.outer), dirname(owner)).split('\\').join('/'));
});
