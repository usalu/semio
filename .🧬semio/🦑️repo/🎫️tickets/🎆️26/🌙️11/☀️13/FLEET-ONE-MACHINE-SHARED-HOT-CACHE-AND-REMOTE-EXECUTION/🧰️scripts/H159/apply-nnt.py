import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
N=LIB+"🧪️tests/✂️node-native-typescript/🟦️.ts"
S="stage-3"
edit(S,N,'import { readFileSync, realpathSync } from "node:fs";','import { readdirSync, readFileSync, realpathSync } from "node:fs";')
edit(S,N,'''/** 📦️ Workspace package entries a vite/vitest config externalizes''','''/** 🗂️ The TypeScript sources of the checkout found by walking its directories, never through a git index (a worker replica and a land overlay have none): the directories the repository ignores by name (`.git`, installed packages, caches, build output, generated and ticket folders) are not entered. */
function checkoutTypeScriptSources(directory: string = root, found: string[] = []): string[] {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (!/^(\\.git|node_modules|target.*|\\.tmp.*|\\.cache|dist|\\u{1F4E4}\\uFE0F.*|\\u{1F5D1}\\uFE0Fgenerated|generated|\\.\\u{1F9EC}\\uFE0Fsemio)$/u.test(entry.name)) checkoutTypeScriptSources(join(directory, entry.name), found);
    } else if (entry.isFile() && /\\.m?ts$/u.test(entry.name)) found.push(relative(root, join(directory, entry.name)).replaceAll("\\\\", "/"));
  }
  return found.sort();
}

/** 📦️ Workspace package entries a vite/vitest config externalizes''')
edit(S,N,'''  const listed = spawnSync("git", ["ls-files", "-z", "--", "*.ts", "*.mts"], { cwd: root, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  expect(listed.status, listed.stderr).toBe(0);
''','')
edit(S,N,'''const configs = listed.stdout.split("\\0").filter((path) => path && !path.startsWith(".\\u{1F9EC}semio/")).map((path) => join(root, path)).filter((path) => {''','''const configs = checkoutTypeScriptSources().map((path) => join(root, path)).filter((path) => {''')
