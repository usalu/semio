import schema from "../🧬️schema/🔣️.json" with { type: "json" };

/** ⏱️ One unit that waits in the broker: for a grant growth (`growth`), in its queue behind running units (`queue`), in its queue behind work the queue does not order, such as exclusive units, that holds the whole budget (`exclusive`, a real state that ends by the order of the queue) or in its queue while nothing runs because the host memory guard or swap rate refuses it (`guard`, a hold that ends when the host calms down) or for no such reason (`idle`, the stall); `place` and `count` are 0 for a growth; `foreignMegabytes` is the compile memory held outside the queue.
 * @see ./🧬️schema/🔣️.json (`Policy.waits`) */
export type UnitWaitV1 = Readonly<{ unit: string; reason: "growth" | "queue" | "exclusive" | "guard" | "idle"; predictedMegabytes: number; seconds: number; place: number; count: number; running: number; heldMegabytes: number; budgetMegabytes: number; grantMegabytes: number; foreignMegabytes: number }>;

/** 🏷️ The text of `Messages.waits` that tells the state of one waiting unit. */
export function waitNameV1(row: Pick<UnitWaitV1, "reason">): "growth" | "idle" | "exclusive" | "guard" | "queued" {
  return row.reason === "queue" ? "queued" : row.reason;
}

/** 🔢️ The placeholder values of the texts of one waiting unit. */
export function waitValuesV1(row: UnitWaitV1): Readonly<Record<string, string | number>> {
  return { unit: row.unit, predicted: row.predictedMegabytes, seconds: row.seconds, place: row.place, count: row.count, running: row.running, held: row.heldMegabytes, budget: row.budgetMegabytes, grant: row.grantMegabytes, foreign: row.foreignMegabytes };
}

/** 📣️ Describes one waiting unit (`Messages.waits`) in the given language. */
export function formatWaitV1(language: "en" | "de", name: keyof typeof schema.definitions.Messages.const.en.waits, values: Readonly<Record<string, string | number>>): string {
  return schema.definitions.Messages.const[language].waits[name].replace(/\{([a-z]+)\}/gu, (match, key: string) => key in values ? String(values[key]) : match);
}
