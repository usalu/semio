import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";

const source = import.meta.dir;
const vectors = await Bun.file(join(source, "bim-schedule-place-command.vectors.json")).json();

test("the Schedule Place host command preserves exact unsigned wire generations", () => {
    const db = new Database(":memory:");
    try {
        const query = db.query(`
            WITH payload(doc) AS (VALUES (?1))
            SELECT json_type(doc, '$.window') = 'text' AND length(json_extract(doc, '$.window')) > 0
                AND json_type(doc, '$.generation') = 'text'
                AND json_extract(doc, '$.generation') NOT GLOB '*[^0-9]*'
                AND substr(json_extract(doc, '$.generation'),1,1) BETWEEN '1' AND '9'
                AND (length(json_extract(doc, '$.generation')) < 20
                    OR (length(json_extract(doc, '$.generation')) = 20
                        AND json_extract(doc, '$.generation') <= '18446744073709551615'))
                AS accepted FROM payload
        `);
        for (const row of vectors.cases) {
            const generation = row.generation;
            const valid = row.window.length > 0 && typeof generation === "string" && /^[1-9][0-9]{0,19}$/.test(generation)
                && BigInt(generation) <= 18446744073709551615n;
            expect(valid).toBe(row.accepted);
            expect(Boolean((query.get(JSON.stringify(row)) as { accepted: number }).accepted)).toBe(row.accepted);
        }
    } finally { db.close(); }
});

const root = join(source, "🗑️generated");
const host = await Bun.file(join(root, "bim-schedule-place-host-command-review.json")).json();
const transport = await Bun.file(join(root, "bim-schedule-place-host-transport-review.json")).json();
async function staged(review: typeof host, suffix: string): Promise<string> {
    const rows = review.changes.filter((row: { path: string }) => row.path.endsWith(suffix));
    expect(rows).toHaveLength(1);
    const bytes = await Bun.file(join(root, "schedule-place-host-objects", rows[0].after)).bytes();
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(rows[0].after);
    return new TextDecoder().decode(bytes);
}

test("the mounted host takes the typed chrome route and uses the same schedule for demand", async () => {
    const editor = await staged(host, "/✏️editor/🦀️.rs");
    const bridge = await staged(host, "/🔀️args-bridge/🦀️.rs");
    const retained = await staged(host, "/🗃️io-and-retained-commands/🦀️.rs");
    const app = await staged(host, "/🖥️play-app/🦀️.rs");
    const gestures = await staged(transport, "/🧵️gestures/🦀️.rs");
    expect(editor).toContain('"prepareSchedulePlace" as "prepare-schedule-place" => prepare_schedule_place::PrepareSchedulePlace, [HostOnly]');
    expect(editor).toContain("if is_preparation_tool($id) { action.chrome() }");
    expect(bridge).toContain('only(fold(args, &[], &[]), &["window", "generation"])');
    expect(retained).toContain('&["prepareSectionOutline", "prepareSchedulePlace"]');
    expect(app).toContain("Place::selected_schedule(snapshot, elements, library)");
    expect(app).toContain("wanted.with(ModelNode::Schedule(schedule.to_owned()))");
    expect(app).toContain('action: "prepareSchedulePlace".into()');
    expect(app).toContain("analyse_model::wake, analyse_model::retry_schedule_place_dispatch");
    expect(gestures).toContain("if self.dispatching.is_some() { return None }");
    expect(gestures).toContain("!Arc::ptr_eq(&slot.request, &request) || request.cancelled()");
});
