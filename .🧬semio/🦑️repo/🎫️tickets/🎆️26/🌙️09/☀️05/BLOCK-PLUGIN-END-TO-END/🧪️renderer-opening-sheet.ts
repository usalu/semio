import { chromium } from "playwright";
import { readFileSync } from "node:fs";
const dir = process.argv[2]!, names = ["shade-dark-before", "shade-dark-after", "shade-light-before", "shade-light-after", "opening-unpainted-progress", "opening-painted"];
const b = await chromium.launch({ channel: "chrome" });
const p = await b.newPage({ viewport: { width: 980, height: 100 } });
await p.setContent(`<body style="margin:0;display:grid;grid-template-columns:480px 480px;gap:20px;font:12px sans-serif;background:#888">${names.map(n => `<figure style="margin:0"><img width=480 src="data:image/png;base64,${readFileSync(`${dir}/${n}.png`).toString("base64")}"><figcaption>${n}</figcaption></figure>`).join("")}</body>`);
await p.screenshot({ path: `${dir}/sheet.png`, fullPage: true });
await b.close();
