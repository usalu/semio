import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {panel, until, type Context, type Scenario} from "../lib.ts";
import {energyModel, fresh, openFile} from "../files.ts";
import fixture from "../gbxml-opening-observation.json" with {type: "json"};
import {openingReceipt} from "../gbxml-opening-observation.ts";

export const scenario: Scenario = {id:"notice-probe", title:"Observe file import notices from selection onward", async run(context: Context) {
  await fresh(context);
  await context.page.evaluate(() => {
    const state = window as any;
    state.noticeHistory = [];
    const sample = () => document.querySelectorAll("[data-notice-code]").forEach(node => {
      const event = {at:Math.round(performance.now()), code:node.getAttribute("data-notice-code"), text:node.textContent?.trim()};
      const previous = state.noticeHistory.at(-1);
      if (!previous || previous.code !== event.code || previous.text !== event.text) state.noticeHistory.push(event);
    });
    new MutationObserver(sample).observe(document.documentElement, {subtree:true, childList:true, characterData:true, attributes:true, attributeFilter:["data-notice-code"]});
    sample();
  });
  const history = () => context.page.evaluate(() => (window as any).noticeHistory as {at:number;code:string;text:string}[]);
  const gbxml = energyModel("io", "import", "deserializers", "artifacts", "xml", "1.0", "gbxml", "tests", "fixtures", "imperial-two-rooms.xml");
  const foreign = join(context.out,"notice-foreign.xml");
  writeFileSync(foreign, '<?xml version="1.0"?><catalog><book>Not a building</book></catalog>');
  const before = await history();
  await openFile(context,gbxml);
  context.check("gbXML model opened", await until(async () => (await panel(context,"artifact")).some(row => row.text.includes("a-south")), 60_000, 250));
  await context.page.waitForTimeout(1000);
  const after = await history();
  const first = after.slice(before.length);
  context.check("gbXML warning observed", first.some(item => item.code === fixture.noticeCode && openingReceipt(item.text, "en")), JSON.stringify(first));
  await openFile(context,foreign);
  await context.page.waitForTimeout(5000);
  const second = (await history()).slice(after.length);
  context.check("foreign XML refusal observed", second.some(item => item.code === "energy.import.not-gbxml"), JSON.stringify(second));
  context.check("foreign XML leaves model", (await panel(context,"artifact")).some(row => row.text.includes("a-south")));
  console.log("[notice-history]",JSON.stringify({gbxml:first,foreign:second}));
}};
