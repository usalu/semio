import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import offers from "./offered-events.json";

test("a guest continuation removes only an admitted event from the queue", () => {
  const db = new Database(":memory:");
  try {
    const queue = db.query("SELECT value FROM json_each(?) ORDER BY key LIMIT -1 OFFSET ?");
    for (const { before, admitted, after } of offers) {
      expect(queue.values(JSON.stringify(before), Number(admitted)).flat()).toEqual(after);
    }
  } finally {
    db.close();
  }
});
