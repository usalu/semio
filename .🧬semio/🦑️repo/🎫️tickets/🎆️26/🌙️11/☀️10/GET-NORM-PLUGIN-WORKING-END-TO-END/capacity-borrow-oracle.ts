import assert from "node:assert/strict";
import { Database } from "bun:sqlite";

const cases = await Bun.file(process.argv[2]!).json();
using db = new Database(":memory:");
const oracle = db.query(`with input(value) as (select json(?1)), plans as (
  select value, json_extract(value, '$.issued') issued, json_extract(value, '$.carried') carried from input
), mismatch as (
  select *, exists(select key,type,atom from json_each(issued) except select key,type,atom from json_each(carried))
    or exists(select key,type,atom from json_each(carried) except select key,type,atom from json_each(issued)) unequal from plans
)
select case
  when issued is not null and carried is not null and unequal then 'issued'
  when not json_extract(value, '$.retained') and issued is null then 'authority'
  when json_extract(value, '$.retained') and (
    coalesce(json_extract(coalesce(issued, carried),'$.memoryMegabytes'),json_extract(value,'$.booked')) != json_extract(value,'$.booked')
    or coalesce(json_extract(coalesce(issued, carried),'$.fixedMegabytes'),0) != 0
  ) then 'reservation'
  else null
end as reason from mismatch`);

for (const row of cases) {
  const { reason } = oracle.get(JSON.stringify(row)) as { reason: "issued" | "authority" | "reservation" | null };
  assert.equal(reason === null, row.expected, row.name);
  if (reason) {
    const english = { issued: "issued parent plan", authority: "authority to borrow", reservation: "retained reservation" };
    const german = { issued: "ausgegebenen übergeordneten Plan", authority: "Berechtigung zum Borgen", reservation: "gehaltenen Reservierung" };
    assert.ok(row.refusal.en.includes(english[reason]), row.name);
    assert.ok(row.refusal.de.includes(german[reason]), row.name);
  }
}
console.log(`SQLite verified ${cases.length} borrowed capacity plan cases and their expected refusal categories`);
