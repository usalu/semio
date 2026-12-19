import { launch, geometry, played } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const [quiz, level]=process.argv.slice(2);
const b = await launch();
const ctx = await b.newContext({ viewport:{width:1440,height:900}, locale:"de-DE", storageState: await played(b) });
await ctx.addInitScript(([k])=>localStorage.setItem(k,"true"),[geometry.introducedKey]);
const p = await ctx.newPage(); p.setDefaultTimeout(15000);
await p.goto("http://127.0.0.1:6061/#"+quiz,{waitUntil:"domcontentloaded"});
await p.waitForTimeout(3000);
await p.getByText(new RegExp(level)).first().click();
await p.getByRole("button",{name:/Starten|Start|Nochmal/}).first().click();
await p.waitForSelector('[data-card="run"]');
for (let i=0;i<12;i++){
  await p.waitForTimeout(1500);
  console.log(i, await p.evaluate(()=>{const r=document.querySelector('[data-card="run"]');return [...r.querySelectorAll("select,[data-course-item],[data-course-drop],input,svg[role=img],canvas,[data-kind]")].reduce((m,e)=>{const k=e.tagName+(e.dataset.kind?":"+e.dataset.kind:"")+(e.dataset.courseItem!==undefined?":item":"")+(e.dataset.courseDrop!==undefined?":drop":"");m[k]=(m[k]||0)+1;return m},{})}), await p.evaluate(()=>[...document.querySelectorAll("button")].map(x=>x.innerText.trim()+(x.disabled?"(dis)":"")).filter(t=>/Weiter|Nächste|abgeben|Zurück|Tipp/.test(t)).join(" ; ")));
  const n=p.getByRole("button",{name:/Nächste Aufgabe/}).first();
  if(!(await n.count())||await n.isDisabled()) break; await n.click();
}
await b.close();
