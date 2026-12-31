import {type Check, type Context, verdict} from "./lib.ts";

/** 🧾️ Closes a completed browser scenario and accounts for its final observations. */
export async function finishScenarioEvidence(
  context: Pick<Context, "page" | "check">,
  checks: readonly Check[],
  scenario: string,
  crashed: () => boolean,
): Promise<void> {
  if (!crashed()) await context.page.keyboard.press("Escape").catch(() => {});
  const observed = checks.filter(check => check.scenario === scenario);
  if (crashed()) {
    if (!observed.some(check => verdict(check) === "FAIL")) context.check("browser page stayed responsive", false);
  } else if (observed.length === 0) {
    context.check("scenario produced browser evidence", false);
  }
}
