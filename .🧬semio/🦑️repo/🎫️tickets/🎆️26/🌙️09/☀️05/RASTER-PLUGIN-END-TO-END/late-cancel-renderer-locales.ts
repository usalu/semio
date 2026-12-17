import assert from "node:assert/strict";
import { plugin } from "bun";
import { dirname, join, resolve } from "node:path";

const target = join(import.meta.dir, "late-cancel-renderer-stage.ts");
let source = await Bun.file(target).text();
const replace = (anchor: string, value: string) => {
  assert.equal(source.split(anchor).length, 2, "Renderer regression source changed");
  source = source.replace(anchor, value);
};
const table = resolve("🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json");
replace("for(const c of fixture.cases){\n let current=true,effects=0;", `
const notices=await Bun.file(${JSON.stringify(table)}).json();
const expected=notices.notices.find(row=>row.code==="interactive-job.cancellation-already-finished");
assert(expected?.en&&expected?.de&&expected.en!==expected.de);
for(const language of ["en","de"])for(const c of fixture.cases){
 syncShellLabelLocale(language);
 let current=true,effects=0;
 const actual=[];
`);
replace('showTransientNotice:()=>{}', 'showTransientNotice:(...notice)=>actual.push(notice)');
replace('if(c.expect==="not-applied")assert.equal(outcome.detail,"interactive-job.cancellation-already-finished");', `
 const localized=c.expect==="not-applied"?[[expected[language],"info",expected.code]]:[];
 assert.deepEqual(actual,localized,c.id+" notice in "+language);
 if(c.expect==="not-applied"){
  assert.equal(outcome.detail,expected.code);
  assert.equal(outcome.notified,true);
 }
`);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
await plugin({
  name: "raster-late-cancel-renderer-locales",
  setup(builder) {
    builder.onLoad({filter: /late-cancel-renderer-stage[.]ts$/}, () => ({
      contents: source, loader: "ts", resolveDir: dirname(target),
    }));
  },
});
await import(target);
console.log("Late cancellation notices match the framework language-neutral EN and DE fixture");
