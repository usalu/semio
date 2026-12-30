import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const pairs=[["empty-export-sealed.ts","empty-export-journey.ts"],["svg-layers-sealed.ts","svg-layers-journey.ts"],["text-order-sealed.ts","text-order-journey.ts"],["print-frame-sealed.ts","print-frame-journey.ts"],["page-pick-sealed.ts","page-pick-journey.ts"],["svg-whole-keyboard-sealed.ts","svg-whole-keyboard-journey.ts"],["png-transform-sealed.ts","png-transform-journey.ts"],["form-parent-save-sealed.ts","form-parent-save-journey.ts"],["svg-task-sealed.ts","svg-task-journey.ts"]];
test("nine standalone wrappers select their registered locale handlers",()=>{
 for(const [wrapper,journey] of pairs){const a=readFileSync(join(import.meta.dir,wrapper),"utf8"),b=readFileSync(join(import.meta.dir,journey),"utf8");
  const needle='join(import.meta.dir,"'+journey+'"),"en","de"';expect(a).toContain(needle);
  expect(b).toMatch(/runSteps\(\[["']en["'],\s*["']de["']\],\s*\{\s*en\s*:/u);expect(b).toMatch(/\bde\s*:\s*b\s*=>/u);
 }
});
