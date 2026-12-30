/** 🖍️ Renders the owned Draw emblem as the site card and the two installed icon sizes. */
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createCanvas, loadImage } from "@napi-rs/canvas";

const site = process.argv[2] ?? "✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🌐️site";
const emblem = await loadImage(await readFile(join(site, "emblem.svg")));
for (const size of [192, 512]) {
  const icon = createCanvas(size, size), context = icon.getContext("2d");
  const padding = Math.round(size / 16);
  context.drawImage(emblem, padding, padding, size - padding * 2, size - padding * 2);
  await writeFile(join(site, `icon-${size}.png`), icon.toBuffer("image/png"));
}
const card = createCanvas(1200, 630), context = card.getContext("2d");
context.fillStyle = "#001117";
context.fillRect(0, 0, 1200, 630);
context.strokeStyle = "#244049";
context.lineWidth = 1;
context.beginPath();
for (let x = 660; x <= 1164; x += 36) {
  context.moveTo(x + 0.5, 54);
  context.lineTo(x + 0.5, 576);
}
for (let y = 54; y <= 576; y += 36) {
  context.moveTo(660, y + 0.5);
  context.lineTo(1164, y + 0.5);
}
context.stroke();

context.strokeStyle = "#34d1bf";
context.lineWidth = 2;
context.strokeRect(696, 90, 432, 432);
context.fillStyle = "#001117";
context.fillRect(707, 101, 410, 410);
context.drawImage(emblem, 737, 131, 350, 350);
for (const x of [696, 1128]) for (const y of [90, 522]) {
  context.fillStyle = "#001117";
  context.fillRect(x - 5, y - 5, 10, 10);
  context.strokeRect(x - 5, y - 5, 10, 10);
}
context.fillStyle = "#34d1bf";
context.font = "36px sans-serif";
context.fillText("semio ·", 84, 232);
context.fillStyle = "#f7f3e3";
context.font = "bold 156px sans-serif";
context.fillText("draw", 77, 380);
context.fillStyle = "#ff344f";
context.fillRect(86, 426, 108, 6);
await writeFile(join(site, "social.png"), card.toBuffer("image/png"));
