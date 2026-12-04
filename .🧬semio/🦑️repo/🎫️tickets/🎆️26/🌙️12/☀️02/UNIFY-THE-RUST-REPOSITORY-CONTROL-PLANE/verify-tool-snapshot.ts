import {spawnSync} from "node:child_process";
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [binary, root] = process.argv.slice(2);
const surface = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/🟦️.ts";
const {runToolsCommandV1} = await import(pathToFileURL(join(root, surface)).href);
for (const language of ["en", "de"]) {
    const environment = {...process.env, SEMIO_LANGUAGE:language, SEMIO_WORKSPACE_ROOT:root};
    const lines: string[] = [];
    assert.equal(await runToolsCommandV1(["list","--json"],{environment,root,write:(line:string)=>lines.push(line)}),0);
    const expected = JSON.parse(lines.join("\n"));
    const actual = spawnSync(binary,["--lang="+language,"tools","list","--json"],{env:environment,cwd:root,encoding:"utf8",timeout:10000});
    assert.equal(actual.status,0,actual.stderr);
    assert.deepEqual(JSON.parse(actual.stdout),expected);
    console.log(language,expected.length,"tool resolutions match TypeScript");
}
