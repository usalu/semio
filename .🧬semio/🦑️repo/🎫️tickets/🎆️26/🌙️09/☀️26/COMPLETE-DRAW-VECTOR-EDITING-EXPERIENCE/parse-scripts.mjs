/** 🔣️ Parses TypeScript and TSX texts with the esbuild of the repository. Reads `{"root", "files": [{"path", "text"}]}` from standard input and answers
 * `[{"path", "error"}]` for those that do not parse. Used by `apply-after-picture.py` before it writes anything. */
let input = "";
for await (const chunk of process.stdin) input += chunk;
const { root, files } = JSON.parse(input);
const esbuild = await import(`${root}/node_modules/esbuild/lib/main.js`);
const faults = [];
for (const file of files) {
  try {
    esbuild.transformSync(file.text, { loader: file.path.endsWith("x") ? "tsx" : "ts", logLevel: "silent" });
  } catch (error) {
    const first = error.errors?.[0];
    faults.push({ path: file.path, error: first ? `line ${first.location?.line}: ${first.text}` : String(error.message) });
  }
}
process.stdout.write(JSON.stringify(faults));
