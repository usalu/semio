/** 🪟️ Checks the dock's owned-tab pattern with axe-core in Chromium. */
import {chromium, args} from "./acceptance/site-context.ts";
import axe from "axe-core";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧪️tests/dock-aria.json";
const browser = await chromium.launch({headless:true,args});
try {
  const page = await browser.newPage();
  await page.setContent('<div><div role="tablist" aria-label="Window tabs" aria-owns="a b"></div><div><button id="a" role="tab" aria-selected="true">A</button><button aria-label="Close A">×</button><span role="img" aria-label="Drag A">⋮</span></div><div><button id="b" role="tab" aria-selected="false">B</button><button aria-label="Close B">×</button><span role="img" aria-label="Drag B">⋮</span></div></div>');
  await page.addScriptTag({content:axe.source});
  const result = await page.evaluate(async rules => (await (window as any).axe.run(document, {runOnly:rules})).violations, fixture.rules);
  if (result.length) throw new Error(JSON.stringify(result));
  const cdp = await page.context().newCDPSession(page), tree = await cdp.send("Accessibility.getFullAXTree");
  const list = tree.nodes.find((node: any) => node.role?.value === "tablist");
  const children = list?.childIds?.map((id: string) => tree.nodes.find((node: any) => node.nodeId === id)).filter((node: any) => node?.role?.value === "tab").map((node: any) => node.name?.value);
  if (JSON.stringify(children) !== JSON.stringify(fixture.tabNames)) throw new Error(`accessibility tree order: ${JSON.stringify(children)}`);
  console.log("Owned tabs and named pointer handles pass axe ARIA rules.");
} finally { await browser.close(); }
