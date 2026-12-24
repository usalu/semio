import {type Scenario} from "../lib.ts";

export const scenario: Scenario = {id: "console", title: "No console or page errors", async run(context) {
  context.check("no console errors", !context.errors.length, `${context.errors.length} errors, first: ${context.errors[0]?.slice(0, 200) ?? "none"}`);
}};
