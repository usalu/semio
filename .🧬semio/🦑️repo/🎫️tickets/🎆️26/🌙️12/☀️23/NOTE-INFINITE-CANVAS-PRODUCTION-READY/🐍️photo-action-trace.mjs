import sharp from "sharp";
import { blocks, clearNote, journey, persisted, spot, until, utility } from "./🐍️journey-lib.mjs";

await journey("photo-action-trace", async (_, { context, open, lines }) => {
  await context.route("**/*renderer*.js", async (route) => {
    const response = await route.fetch();
    let body = await response.text();
    if (!body.includes("await dispatchDirectBrowserActorCommand(")) return route.fulfill({ response, body });
    body = body.replace("const result3 = await dispatchDirectBrowserActorCommand(", "console.log('PHOTO-ACTION begin', action.action, inputSeq); const result3 = await dispatchDirectBrowserActorCommand(");
    body = body.replace("const guestRefusal = result3.outcome ===", "console.log('PHOTO-ACTION reply', action.action, inputSeq, result3.outcome, JSON.stringify(result3.started)); const guestRefusal = result3.outcome ===");
    body = body.replace("listener({ instanceId: targetSession.instanceId, operation: started.operation });", "console.log('PHOTO-ACTION terminal', action.action, inputSeq, started.operationId); listener({ instanceId: targetSession.instanceId, operation: started.operation });");
    await route.fulfill({ response, body });
  });
  const page = await open();
  await clearNote(page);
  await persisted(page);
  const image = await sharp({ create: { width: 200, height: 100, channels: 3, background: "#3070c0" } }).webp().toBuffer();
  for (let i = 0; i < 2; i++) {
    await utility(page, "Image", "Bild");
    const chooser = page.waitForEvent("filechooser");
    const at = await spot(page, 0.3 + i * 0.3, 0.4);
    await page.mouse.click(at.x, at.y);
    await (await chooser).setFiles({ name: `photo-${i}.webp`, mimeType: "image/webp", buffer: image });
    await utility(page, "Direct", "Direkt");
    await until(page, (items) => items.length > i, 30000);
    await page.waitForTimeout(3000);
  }
  await page.waitForTimeout(35000);
  console.log(lines.filter((line) => line.includes("PHOTO-ACTION") || line.includes("refused")).join("\n"));
  console.log("projected", (await blocks(page)).map((block) => block.id));
}, { boot: false });
