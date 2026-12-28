/** 🔬️ Lists the inspector rows of a picked pen path, before and with the Edit Nodes tool. */
export default async (s, { penPath, nodes }) => {
  const id = await penPath(s);
  await s.pick(id);
  const list = async label => {
    const panel = await s.panel("inspection");
    const ids = await panel.locator('[id*="drawing-inspector."]').evaluateAll(list => list.map(e => e.id.split("drawing-inspector.")[1]));
    console.log(label, ids.filter(id => /node|path/i.test(id)).join(" "));
    const rows = await panel.locator('[role="treeitem"]').allInnerTexts();
    console.log(label, "tail", JSON.stringify(rows.slice(-12)));
    await s.page.screenshot({ path: `${s.folder}/${label}.png` });
  };
  await list("plain");
  await nodes(s);
  await new Promise(r => setTimeout(r, 1500));
  await list("editnodes");
  const header = (await s.panel("inspection")).getByText(/PATH NODES|PFADKNOTEN/i).first();
  await header.click(); await new Promise(r => setTimeout(r, 1500));
  await list("clicked");
};
