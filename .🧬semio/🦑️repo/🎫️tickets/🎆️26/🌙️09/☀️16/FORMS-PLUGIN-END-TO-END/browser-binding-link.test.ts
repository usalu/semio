import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { build } from "esbuild";
import fixture from "./browser-binding-link.json";

test("document close links the actual shared writer-release export", async () => {
 const entry=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts");
 const source=await readFile(entry,"utf8"), imported=source.match(/import \{ releaseBrowserDocumentBindingV1 \} from "([^"]+)"/u)?.[1];
 expect(imported).toBe(fixture.import);
 const owner=resolve(dirname(entry),fixture.import);
 const result=await build({entryPoints:[entry],bundle:true,write:false,platform:"browser",format:"esm",plugins:[{name:"only-writer-owner",setup(builder){builder.onResolve({filter:/.*/},args=>args.kind==="entry-point"||resolve(args.resolveDir,args.path)===owner?undefined:{path:args.path,external:true});}}]});
 expect(result.outputFiles.length).toBe(1);
 expect(result.outputFiles[0]!.text).toContain(fixture.name);
});
