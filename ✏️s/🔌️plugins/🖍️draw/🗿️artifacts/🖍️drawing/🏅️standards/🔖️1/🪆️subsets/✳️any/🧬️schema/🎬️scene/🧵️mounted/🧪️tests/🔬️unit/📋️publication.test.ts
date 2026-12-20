import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./📋️publication.json";
import schema from "./📋️publication.schema.json";

const trace = `
  WITH RECURSIVE
  edges(prior, action, next) AS (
    VALUES ('pending', 'poll', 'pending'), ('pending', 'deny', 'pending'),
           ('pending', 'stale', 'pending'), ('pending', 'complete', 'ready'),
           ('pending', 'cancel', 'retiring'), ('ready', 'cancel', 'retiring'),
           ('retiring', 'retire', 'closed')
  ),
  steps(position, action) AS (
    SELECT CAST(key AS INTEGER) + 1, value ->> '$.action' FROM json_each($steps)
  ),
  observations(position, state) AS (
    VALUES (0, 'pending')
    UNION ALL
    SELECT steps.position, edges.next
      FROM observations
      JOIN steps ON steps.position = observations.position + 1
      JOIN edges ON edges.prior = observations.state AND edges.action = steps.action
  )
  SELECT state FROM observations WHERE position > 0 ORDER BY position
`;

test("mounted scene publication traces conform to the neutral schema", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  expect(new Set(fixture.cases.map(({ id }) => id)).size).toBe(fixture.cases.length);
});

for (const { id, steps } of fixture.cases) {
  test(id, () => {
    using database = new Database(":memory:");
    const states = database.query<{ state: string }, { $steps: string }>(trace)
      .all({ $steps: JSON.stringify(steps) })
      .map(({ state }) => state);
    expect(states).toEqual(steps.map(({ state }) => state));
  });
}
