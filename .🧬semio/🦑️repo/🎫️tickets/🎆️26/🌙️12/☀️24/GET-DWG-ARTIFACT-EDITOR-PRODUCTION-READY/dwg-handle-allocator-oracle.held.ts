import { test, expect } from 'bun:test';
import Decimal from 'decimal.js';
import { resolve } from 'node:path';

const base = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧭️edits/';
const fixture = await Bun.file(resolve(process.cwd(), base, '🧪️tests/🧫️fixtures/handle-allocator.json')).json();
Decimal.set({ precision: 30 });
const maximum = new Decimal('18446744073709551615');

test('neutral allocation vectors match independent decimal arithmetic', () => {
  expect(fixture.format).toBe('semio.dwg.handle-allocation/1');
  for (const row of fixture.cases) {
    const allocated: string[] = [];
    let next = Decimal.max(new Decimal(row.header), Decimal.max(0, ...row.objects.map((x: string) => new Decimal(x))).plus(1));
    let fault = false;
    for (let i = 0; i < row.count; i++) {
      if (next.greaterThanOrEqualTo(maximum)) { fault = true; break; }
      allocated.push(next.toFixed(0)); next = next.plus(1);
    }
    expect(allocated, row.name).toEqual(row.allocated);
    expect(fault, row.name).toBe(row.fault);
    expect(!fault && row.count ? next.toFixed(0) : null, row.name).toBe(row.seed);
  }
});

test('edit owner provides checked, lazy internal allocation', async () => {
  const source = await Bun.file(resolve(process.cwd(), base, '🦀️.rs')).text();
  expect(source).toContain('pub fn allocate(&mut self) -> Result<u64, DwgEditFault>');
  expect(source).toContain('.checked_add(1)');
  expect(source).not.toContain('header.relations.handle_seed.max(drawing.handle_seed())');
});
