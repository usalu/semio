import Ajv from "ajv";
import fixture from "./draft-receipt-contract.json" with { type: "json" };

type Entry = { generation: number; value: string };
type Capture = { owner: string; generation: number; value: string; committed: boolean };
for (const row of fixture.cases) {
  const pending = new Map<string, Entry>(), highWater = new Map<string, number>(), captures = new Map<string, Capture>(), observed: (string | null)[] = [];
  for (const event of row.events) {
    if (event.op === "edit") {
      if (event.generation! <= (highWater.get(event.owner!) ?? 0)) throw Error("nonmonotonic generation");
      highWater.set(event.owner!, event.generation!);
      pending.set(event.owner!, { generation: event.generation!, value: event.value! });
    } else if (event.op === "capture") {
      const current = pending.get(event.owner!);
      if (current?.generation === event.generation) captures.set(event.id!, { owner: event.owner!, ...current, committed: false });
    } else if (event.op === "commit") {
      const capture = captures.get(event.id!);
      if (capture && event.success) capture.committed = true;
    } else if (event.op === "ack") {
      const capture = captures.get(event.id!), current = pending.get(event.owner!);
      if (capture?.committed && capture.owner === event.owner && capture.generation === event.generation && current?.generation === capture.generation && current.value === capture.value) pending.delete(event.owner!);
    } else if (event.op === "reload") observed.push(pending.get(event.owner!)?.value ?? null);
    else throw Error("unknown event");
  }
  const validate = new Ajv().compile({ const: row.expected });
  if (!validate(observed)) throw Error(row.name + ": " + JSON.stringify(observed));
  console.log(JSON.stringify({ case: row.name, observed, independentSchemaPass: true }));
}
