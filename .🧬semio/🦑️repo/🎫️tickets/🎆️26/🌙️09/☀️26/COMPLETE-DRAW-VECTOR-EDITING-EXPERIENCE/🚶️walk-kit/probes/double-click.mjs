/** 🔬️ Double click with Select on a path, on a group and on a text: what is selected, whether a text editor opens, what the inspector shows. */
export default async (s, { a, b, mod, penPath }) => {
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const seen = () => s.page.evaluate(() => ({
    status: document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.replace(/\s+/g, " ").trim(),
    editor: document.activeElement?.tagName === "TEXTAREA",
    selected: [...document.querySelectorAll('[role="treeitem"][id^="panel:framework.panel.artifact/"][aria-selected="true"]')].map(e => e.textContent.replace(/\s+/g, " ").trim().slice(0, 30)),
    nodes: !!document.querySelector('[id*="drawing-inspector.node."]'),
  }));
  const cases = {
    path: [async () => { await penPath(s); }, [0.4, 0.3]],
    group: [async () => { await s.shape(a); await s.shape(b); await s.key(`${mod}+a`); await sleep(1500); await s.key(`${mod}+g`); }, [0.37, 0.4]],
    text: [async () => { await s.tool("text", "t"); await s.click([0.4, 0.4]); await s.typeText("Hallo"); await s.key("Escape"); }, [0.41, 0.4]],
  };
  for (const [name, [make, point]] of Object.entries(cases)) {
    try {
      await s.goto(); await s.blank(); await s.panel("artifact"); await s.panel("inspection");
      await make(); await sleep(3000);
      await s.tool("selectDirect", "v"); await s.key(`${mod}+Shift+a`); await sleep(1500);
      await s.clear(await s.at(point)); await s.page.mouse.dblclick(...await s.at(point)); await sleep(3000);
      console.log(`[dblclick] ${name}: ${JSON.stringify(await seen())}`);
      await s.page.screenshot({ path: `${s.folder}/${name}.png` });
    } catch (error) { console.log(`[dblclick] ${name}: probe stopped: ${String(error.message).split("\n")[0]}`); }
  }
};
