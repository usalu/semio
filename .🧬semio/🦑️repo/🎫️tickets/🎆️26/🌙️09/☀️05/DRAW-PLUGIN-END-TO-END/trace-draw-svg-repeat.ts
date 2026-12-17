/** 🔍 Runs the existing Draw journey with browser-side archive custody observations. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

const { repoCacheDirectory } = require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(), "tools", "ms-playwright");

const journey = resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs");
const probe = pathToFileURL(resolve(import.meta.dir, "svg-repeat-browser-probe.mjs")).href;
const anchor = "const page = await context.newPage();";
plugin({ name: "draw-svg-repeat-observer", setup(builder) {
  builder.onLoad({ filter: /browser[/\\]🟦️\.mjs$/u }, ({path}) => {
    if (path !== journey) return;
    const source = readFileSync(path, "utf8");
    if (source.split(anchor).length !== 2) throw Error("Draw journey page setup changed");
    const errorCheck = "if (message.type() === \"error\" || message.type() === \"warning\" && value.includes(\"refused: dispatch-failed\")) errors.push(value);";
    if (source.split(errorCheck).length !== 2) throw Error("Draw journey console handling changed");
    const instrumented = source.replace(errorCheck, "if (!(/^draw-pdf (?:stage=|calls=)/.test(value) || value.startsWith(\"[TRACE]\") && /document load stalled|replacement wait|original return (?:claim denied|origin wait)|\\b14w\\b/i.test(value)) && (message.type() === \"error\" || message.type() === \"warning\" && value.includes(\"refused: dispatch-failed\"))) errors.push(value);");
    return { contents: instrumented.replace(anchor, `${anchor}\nawait (await import(${JSON.stringify(probe)})).observeRepeatImport(page, report);`), loader: "js" };
  });
} });
await import(journey);
