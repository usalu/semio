import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

const root = import.meta.dir + "/🗑️generated";
const vectors = await Bun.file(import.meta.dir + "/bim-retained-schedule-owner-quote.vectors.json").json();
const review = await Bun.file(root + "/bim-schedule-place-worker-funding-review.json").json();

test("retained work quotes and steps use the same mounted owner", async () => {
    const bytes = await Promise.all(review.changes.map(async (row: { after: string }) => {
        const value = await Bun.file(root + "/schedule-place-worker-funding-objects/" + row.after).bytes();
        expect(Bun.SHA256.hash(value, "hex")).toBe(row.after);
        return new TextDecoder().decode(value);
    }));
    expect(bytes[0]).toContain("(**self).work_demands_with_instance_owner(input, owner, maximum_copy_bytes)");
    expect(bytes[1]).toContain("let owner = self.producer_instance_operation_owner.as_ref();");
    expect(bytes[1]).toContain("work.work_demands_with_instance_owner(&input, owner,");
    expect(bytes[1]).toContain("work.step_with_publication(&input, owner,");
    expect(bytes[0]).toContain("(**self).close_step_with_instance_owner(command, owner, cx)");
    expect(bytes[1].split("work.close_step_with_instance_owner(self.command.as_deref(), self.producer_instance_operation_owner.as_ref(), cx)?")).toHaveLength(3);
    const quote = bytes[1].indexOf("work.work_demands_with_instance_owner");
    const gate = bytes[1].indexOf("if !cx.retained_work_can_enter(demand)", quote);
    expect(gate).toBeGreaterThan(quote);
    expect(gate).toBeLessThan(bytes[1].indexOf("work.step_with_publication(&input, owner,", gate));
    const db = new Database(":memory:");
    try {
        const query = db.query(`SELECT CASE WHEN ?2 THEN json_array('quote:' || ?1, 'step:' || ?1)
            ELSE json_array('quote:' || ?1) END AS events`);
        for (const row of vectors.cases) {
            const result = query.get(row.owner, Number(row.admitted)) as { events: string };
            expect(JSON.parse(result.events)).toEqual(row.events);
        }
    } finally { db.close(); }
});
