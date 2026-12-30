/** 🧪️ Times the published startup recipe over the existing Pages tree's actual path inventory. */
import {startup} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/release.mjs";
import patterns from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/startup.json";

const root = process.argv[2];
if (!root) throw Error("A Pages tree is required");
const release = await Bun.file(`${root}/release.json`).json() as {trees: string[]};
const names = (await Array.fromAsync(new Bun.Glob("**/*").scan({cwd: root, onlyFiles: true})))
  .filter(name => release.trees.some(tree => `/${name}`.startsWith(tree)));
const select = () => startup(names, patterns, () => ({size: 1, wire: 1}));
const expected = JSON.stringify(select()), measurements: number[] = [];
for (let index = 0; index < 21; index++) {
  const started = performance.now();
  const actual = JSON.stringify(select());
  measurements.push(performance.now() - started);
  if (actual !== expected) throw Error("Startup selection changed between samples");
}
measurements.sort((a, b) => a - b);
console.log(JSON.stringify({files: names.length, chosen: JSON.parse(expected).length, resultSha256: Bun.SHA256.hash(expected, "hex"), medianMs: measurements[10]}));
