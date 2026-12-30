// 🔬️ Run the local recognizer behind a repository-owned raster/word boundary.
const fs = require("node:fs");
const path = require("node:path");
const { createRequire } = require("node:module");
const root = path.resolve(process.argv[2]);
const requireLocal = createRequire(path.join(root, "package.json"));
const { createWorker } = requireLocal("tesseract.js");
const expected = JSON.parse(fs.readFileSync(path.join(root, "expected.json"), "utf8"));
const samples = [];
const start = performance.now();
let peakRss = process.memoryUsage().rss;
const sample = setInterval(() => { peakRss = Math.max(peakRss, process.memoryUsage().rss); }, 20);
async function recognize(input) {
  const language = { en: "eng", de: "deu" }[input.language];
  if (!language) throw new Error("unsupported language");
  const started = performance.now();
  const worker = await createWorker(language, 1, {
    langPath: root, gzip: false, cacheMethod: "none",
    corePath: path.join(root, "node_modules", "tesseract.js-core"),
    workerPath: path.join(root, "node_modules", "tesseract.js", "src", "worker-script", "node", "index.js")
  });
  const readyMs = performance.now() - started;
  try {
    const result = await worker.recognize(path.join(root, input.language + ".png"), {}, { blocks: true });
    const words = (result.data.blocks || []).flatMap(block => block.paragraphs)
      .flatMap(paragraph => paragraph.lines).flatMap(line => line.words)
      .map(word => ({ text: word.text, confidence: word.confidence, box: [word.bbox.x0, word.bbox.y0, word.bbox.x1, word.bbox.y1] }));
    return { language: input.language, width: input.width, height: input.height, words, readyMs, elapsedMs: performance.now() - started };
  } finally { await worker.terminate(); }
}
(async () => {
  for (const reference of expected.cases) {
    const actual = await recognize(reference);
    if (actual.words.length !== reference.words.length) throw Error(JSON.stringify({reference, actual}));
    actual.words.forEach((word, i) => {
      const expectedWord = reference.words[i];
      if (word.text !== expectedWord.text || !Number.isFinite(word.confidence) || word.confidence < 0 || word.confidence > 100) throw Error(JSON.stringify({expectedWord, word}));
      const [x0, y0, x1, y1] = word.box;
      if (![x0,y0,x1,y1].every(Number.isFinite) || !(0 <= x0 && x0 < x1 && x1 <= reference.width && 0 <= y0 && y0 < y1 && y1 <= reference.height)) throw Error(JSON.stringify({expectedWord, word}));
      const [a,b,c,d] = expectedWord.box;
      if (x1 <= a || x0 >= c || y1 <= b || y0 >= d || x0 < a-12 || x1 > c+12 || y0 < b-12 || y1 > d+12) throw Error(JSON.stringify({expectedWord, word}));
    });
    samples.push(actual);
  }
  clearInterval(sample);
  const out = { totalMs: performance.now()-start, peakRssBytes: peakRss, maxRssKiB: process.resourceUsage().maxRSS, cases: samples };
  fs.writeFileSync(path.join(root,"result.json"),JSON.stringify(out,null,2));
  console.log(JSON.stringify(out));
})().catch(error => { clearInterval(sample); console.error(error); process.exitCode = 1; });
