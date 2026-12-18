import { writeFileSync } from "node:fs";
const out = process.argv[2];
const viewports = [[375, 812], [430, 932], [768, 1024], [1024, 1366], [1366, 768], [1440, 900], [1920, 1080], [2560, 1440]];
const steps = ["welcome", "learner", "quizzes", "board", "badges", "preferences"];
const cases = [];
for (const [width, height] of viewports) {
  const rem = Math.max(16, width * 0.008333);
  const phone = width < 768;
  const columns = phone ? 1 : width < 1280 ? 2 : 3;
  const gutter = phone ? 16 : width < 1280 ? 32 : width < 1920 ? 32 : 40;
  const gap = phone ? 12 : 16;
  const wide = Math.min(width - 2 * gutter, (width < 1920 ? 80 : 96) * rem);
  const tileWidth = Math.round((wide - (columns - 1) * gap) / columns);
  const left0 = Math.round((width - wide) / 2);
  const tileHeight = Math.round((phone ? 220 : 240) * (rem / 16));
  const top0 = (phone ? 56 : 52) + 16;
  const order = ["learner", "quizzes", "exercises", "board", "badges", "preferences"];
  const targets = {};
  order.forEach((name, index) => {
    const column = index % columns;
    const row = Math.floor(index / columns);
    const rect = { left: left0 + column * (tileWidth + gap), top: top0 + row * (tileHeight + gap), width: tileWidth, height: tileHeight };
    const button = { left: rect.left + rect.width - 140, top: rect.top + rect.height - 56, width: 124, height: 48 };
    const rows = [0, 1, 2].map((i) => ({ left: rect.left + 16, top: rect.top + 56 + i * 56, width: rect.width - 32, height: 48 }));
    targets[name] = { rect, controls: name === "learner" ? [button, ...rows] : [button] };
  });
  const entries = steps.map((id) => (id === "welcome" ? { step: id, target: null } : { step: id, target: targets[id] }));
  cases.push({ id: `${width}x${height}`, viewport: { width, height }, rem, bottomInset: phone ? 56 : 48, topInset: phone ? 56 : 52, box: { width: Math.round(32 * rem), height: Math.round(phone ? 260 : 300) }, steps: entries });
}
writeFileSync(out, JSON.stringify({ $comment: "Synthetic overview layouts (tile grid of the course overview) at the eight viewports of the design brief; targets carry the tile and the rectangles of its controls.", cases }, null, 2) + "\n");
