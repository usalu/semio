import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const folder = import.meta.dir;
const vectors = await Bun.file(folder + "/bim-view-curved-crop.cases.json").json();

test("sampled circular extents distinguish curved crops from the vertex-only filter", () => {
    const db = new Database(":memory:");
    try {
        const sample = db.query(`with recursive
            vertices(i, x, y, b) as (
                select cast(key as integer), json_extract(value,'$[0]'), json_extract(value,'$[1]'), json_extract(value,'$[2]')
                from json_each(:vertices)
            ),
            pairs as (
                select a.x ax, a.y ay, z.x zx, z.y zy, a.b,
                    (z.x-a.x)*(z.x-a.x)+(z.y-a.y)*(z.y-a.y) chord2
                from vertices a join vertices z on z.i = a.i+1
                    or (:closed and a.i=(select max(i) from vertices) and z.i=0)
                where a.b != 0 and (a.x != z.x or a.y != z.y)
            ),
            circles as (
                select *, (ax+zx)/2.0-(zy-ay)*(1-b*b)/(4*b) cx,
                    (ay+zy)/2.0+(zx-ax)*(1-b*b)/(4*b) cy
                from pairs
            ),
            steps(i) as (select 0 union all select i+1 from steps where i<4096),
            samples(x,y) as (
                select x,y from vertices
                union all select
                    cx+sqrt(chord2)*(1+b*b)/(4*abs(b))*cos(atan2(ay-cy,ax-cx)+4*atan(b)*i/4096.0),
                    cy+sqrt(chord2)*(1+b*b)/(4*abs(b))*sin(atan2(ay-cy,ax-cx)+4*atan(b)*i/4096.0)
                from circles cross join steps where :curves
            )
            select coalesce(max(x)>=:x0 and min(x)<=:x1 and max(y)>=:y0 and min(y)<=:y1,0) as visible from samples`);
        for (const { name, vertices, closed, frame: [x0, y0, x1, y1], visible, vertexOnly } of vectors) {
            const args = { ":vertices": JSON.stringify(vertices), ":closed": Number(closed), ":x0": x0, ":y0": y0, ":x1": x1, ":y1": y1 };
            expect(Boolean(sample.get({ ...args, ":curves": 1 }).visible), name).toBe(visible);
            expect(Boolean(sample.get({ ...args, ":curves": 0 }).visible), name).toBe(vertexOnly);
        }
    } finally { db.close(); }
});

test("curved crop and native fixtures have exact, parseable source objects on both baselines", async () => {
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const [mode, pin] of [["frozen", "7b8b7e363ead8f0712dc47071fcc3508fc2907603c896be5953c718d11dcd45b"], ["shared", "237a25675b90b4c9ba01c7123b5f41cc415adecf38eda50f7d8d928c5e18c7f9"]]) {
        const bytes = await Bun.file(folder + "/bim-view-curved-crop-" + mode + "-review.json").bytes();
        expect(Bun.SHA256.hash(bytes, "hex")).toBe(pin);
        const { changes } = JSON.parse(new TextDecoder().decode(bytes));
        expect(changes).toHaveLength(3);
        for (const row of changes) {
            const source = await Bun.file(folder + "/🗑️generated/sheet-objects/" + row.after).text();
            expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
            if (row.path.endsWith(".json")) {
                expect(JSON.parse(source)).toEqual(vectors);
            } else {
                const tree = parser.parse(source);
                expect(tree.rootNode.hasError(), row.path).toBe(false);
                tree.delete();
            }
        }
        const filter = await Bun.file(folder + "/🗑️generated/sheet-objects/" + changes[0].after).text();
        expect(filter).toContain("segment.bounds()");
        expect(filter).toContain("touches(&region.outer, true)");
        expect(filter).toContain("touches(&line.vertices, line.closed)");
    }
    parser.delete();
});
