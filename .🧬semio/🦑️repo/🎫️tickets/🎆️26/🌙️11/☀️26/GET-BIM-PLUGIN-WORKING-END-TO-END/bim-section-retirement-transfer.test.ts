import { expect, test } from 'bun:test';
import { Database } from 'bun:sqlite';
import Parser from 'web-tree-sitter';

const folder = import.meta.dir;
const artifacts = folder + '/🗑️generated';
const cases = await Bun.file(folder + '/bim-section-retirement-transfer.cases.json').json();
const finalReview = await Bun.file(artifacts + '/section-paid-retirement-followup-exact.json').json();
const baseReview = await Bun.file(artifacts + '/section-cold-success-render-followup-exact.json').json();

test('retirement transfer requires custody, an empty destination and a grant', () => {
    const database = new Database(':memory:');
    try {
        const oracle = database.query(`select cast(
            not :occupied and :granted and
            case :kind when 'published' then :obsolete
                else :drained or (not :attached and not :current)
            end as integer) as transfer`);
        for (const fixture of cases) {
            const row = oracle.get({
                ':kind': fixture.kind, ':occupied': Number(fixture.occupied), ':granted': Number(fixture.grant),
                ':obsolete': Number(fixture.obsolete), ':drained': Number(fixture.drained),
                ':attached': Number(fixture.attached), ':current': Number(fixture.current),
            });
            expect(Boolean(row.transfer)).toBe(fixture.transfer);
        }
    } finally { database.close(); }
});

test('maintenance and teardown share a grant that can fund either next transfer', async () => {
    const cases = await Bun.file(folder + '/bim-section-retirement-quote.cases.json').json();
    const database = new Database(':memory:');
    try {
        const maximum = database.query(`select
            coalesce(max(json_extract(value, '$[0]')), 0) as copied,
            coalesce(max(json_extract(value, '$[1]')), 0) as capacity,
            coalesce(max(json_extract(value, '$[2]')), 0) as released,
            coalesce(max(json_extract(value, '$[3]')), 0) as depth
            from json_each(?)`);
        for (const fixture of cases) {
            const row = maximum.get(JSON.stringify(fixture.alternatives));
            expect([row.copied, row.capacity, row.released, row.depth], fixture.named).toEqual(fixture.quote);
        }
    } finally { database.close(); }
});

test('composed transfer and grid postimages match their pins and parse as Rust', async () => {
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load('node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm'));
    const prior = new Map(baseReview.changes.map(row => [row.stage + '/' + row.path, row.after]));
    const edited = finalReview.changes.filter(row => row.path.endsWith('.rs') &&
        row.after !== prior.get(row.stage + '/' + row.path));
    expect(edited).toHaveLength(7);
    for (const row of edited) {
        const bytes = await Bun.file(artifacts + '/sheet-objects/' + row.after).bytes();
        expect(Bun.SHA256.hash(bytes, 'hex')).toBe(row.after);
        const source = new TextDecoder().decode(bytes);
        const syntax = parser.parse(source);
        expect(syntax.rootNode.hasError(), row.path).toBe(false);
        if (source.includes('fn detach_funded')) {
            expect(source).toContain('published_transfer_demand(|_, _| true)');
            expect(source).toContain('closing || ready.obsolete');
            const body = source.slice(source.indexOf('fn detach_funded'), source.indexOf('fn transfer_unpublished'));
            expect(body.indexOf('!effect.funds(demand, 1)?')).toBeGreaterThan(0);
            expect(body.indexOf('std::mem::take(&mut job.index)')).toBeGreaterThan(body.indexOf('!effect.funds(demand, 1)?'));
        }
        syntax.delete();
    }
    parser.delete();
});
