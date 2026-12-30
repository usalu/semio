import { journey } from "./🐍️journey-lib.mjs";

await journey("picker-availability", async (page, { check }) => {
  const pending = page.waitForEvent("filechooser", { timeout: 10000 });
  await page.locator('[id="framework.document.open"]').click();
  const chooser = await pending;
  const accept = await chooser.element().getAttribute("accept");
  check("Note-only picker advertises the available archive format", accept?.split(",").includes(".semio-archive"), accept);
  check("Note-only picker does not advertise unavailable PNG or text editors", !/\.(png|txt)(,|$)/i.test(accept ?? ""), accept);
  check("Note-only picker does not advertise unavailable Markdown or PDF editors", !/\.(md|markdown|pdf)(,|$)/i.test(accept ?? ""), accept);
  await chooser.setFiles([]);
});
