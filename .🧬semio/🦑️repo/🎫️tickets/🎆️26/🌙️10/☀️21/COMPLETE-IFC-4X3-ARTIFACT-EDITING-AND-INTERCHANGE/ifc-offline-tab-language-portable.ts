/** 🌐 Composes tab-local retention of the explicitly chosen editor language. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
const directory=join(root,"🧪️prototype");
const file=join(directory,"loader.ts");
const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
const replace=(body:string,anchor:string,result:string)=>{
  assert.equal(body.split(anchor).length,2);
  return body.replace(anchor,()=>result);
};

export function retainTabLanguageOnReload(old:string){
  assert.equal(digest(old),"e7e7f4f0528c123afc06783d4947bd7903503e678ade0b80360166dfd0680e44");
  const source=replace(old,`function retainedLanguage(): "en" | "de" | undefined {
  try {
    const saved = localStorage.getItem(languagePreference);
    if (isEditorLanguage(saved)) return saved;
  } catch { }
}

function rememberLanguage(): void {
  if (!isEditorLanguage(language.value)) return;
  try { localStorage.setItem(languagePreference, language.value); }
  catch { }
}`,`function retainedLanguage(): "en" | "de" | undefined {
  try {
    const saved = sessionStorage.getItem(languagePreference);
    if (isEditorLanguage(saved)) return saved;
  } catch { }
  try {
    const saved = localStorage.getItem(languagePreference);
    if (isEditorLanguage(saved)) return saved;
  } catch { }
}

function rememberTabLanguage(value: "en" | "de"): void {
  try { sessionStorage.setItem(languagePreference, value); }
  catch { }
}

function rememberLanguage(): void {
  const chosen = language.value;
  if (!isEditorLanguage(chosen)) return;
  rememberTabLanguage(chosen);
  try { localStorage.setItem(languagePreference, chosen); }
  catch { }
}`);
  return replace(source,"if (retained) language.value = retained;",`if (isEditorLanguage(language.value)) {
  rememberLanguage();
} else if (retained) {
  language.value = retained;
  rememberTabLanguage(retained);
}`);
}

const before=readFileSync(file,"utf8");
const after=retainTabLanguageOnReload(before);
export const updates=new Map([[file,after]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll("\\","/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-tab-language-preflight",plan,updates,planFile:"ifc-standalone-r9328-plan.json",
});
