/** 🏠️ The site is self-contained: every request stays on the page's origin, no dev-server route fails, and the start example is open. */
import {boot, panel, type Scenario} from "../lib.ts";

export const scenario: Scenario = {id: "single-host", title: "One host, no server routes, example at start", async run(context) {
  const origin = new URL(context.url).origin, foreign = new Set<string>(), failed = new Set<string>();
  const sent = (request: any): void => {const url = new URL(request.url()); if (/^(http|ws)s?:$/u.test(url.protocol) && url.host !== new URL(origin).host) foreign.add(url.origin);};
  const answered = (response: any): void => {if (response.status() >= 400) failed.add(`${response.status()} ${response.request().method()} ${new URL(response.url()).pathname}`);};
  context.page.on("request", sent);
  context.page.on("response", answered);
  try {
    context.check("boots", await boot(context) !== null);
    await context.page.waitForTimeout(5000);
    context.check("no request to another host", !foreign.size, [...foreign].join(", "));
    context.check("no failing request", !failed.size, [...failed].slice(0, 10).join(", "));
    context.check("an example is open", (await panel(context, "artifact")).length > 5, "tree rows");
  } finally {
    context.page.off("request", sent);
    context.page.off("response", answered);
  }
}};
