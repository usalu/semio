import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const sourcePath = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts";
const old = 'if (!response.ok) throw new Error(`folder backbone write failed (${response.status})`);\n  state.folderArchive = bytes;';
const next = 'if (!response.ok) throw new Error(`folder backbone write failed (${response.status})`);\n  await response.text();\n  state.folderArchive = bytes;';

export function transformFolderWriteTrialV1(served, live) {
  assert.equal(served.split(old).length, 2, "Frozen folder writer does not have one expected write boundary");
  assert.equal(live.split(next).length, 2, "Live folder writer does not have one expected write boundary");
  const transformed = served.replace(old, next);
  new Bun.Transpiler({ loader: "js" }).transformSync(transformed);
  return transformed;
}

export async function installFolderWriteTrialV1(page, home, sourceRoot) {
  const origin = new URL(home).origin;
  const endpoint = new URL(`/@fs${resolve(sourceRoot)}/${sourcePath}`, origin);
  const response = await fetch(endpoint, { signal: AbortSignal.timeout(10000) });
  assert.equal(response.status, 200);
  const served = await response.text();
  const live = await readFile(resolve(process.cwd(), sourcePath), "utf8");
  const transformed = transformFolderWriteTrialV1(served, live);
  let count = 0;
  await page.context().route(url => url.origin === origin && url.pathname === endpoint.pathname, async route => {
    const response = await route.fetch();
    assert.equal(response.status(), 200);
    assert.equal(await response.text(), served, "Frozen folder writer changed during trial");
    count++;
    console.log(`BIM folder write trial intercepted module: ${count}`);
    await route.fulfill({ response, body: transformed });
  });
  return () => { assert.ok(count > 0, "The frozen folder writer was not intercepted"); console.log(`BIM folder write trial applied: ${count}`); };
}
