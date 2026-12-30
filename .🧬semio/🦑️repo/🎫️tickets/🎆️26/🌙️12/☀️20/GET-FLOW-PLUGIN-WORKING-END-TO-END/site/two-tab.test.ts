import { expect, test } from "bun:test";
import Ajv from "ajv";
import { chromium, type Page } from "playwright";
import { runTwoTabDiagnosticV1 } from "./two-tab.ts";
import fixture from "./two-tab.json";
import schema from "./two-tab.schema.json";
import documentLibrary from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json";

const words = { newCommand: { commandId: "new", label: { en: "New", de: "Neu" } }, rename: { id: "rename", label: { en: "Rename", de: "Umbenennen" } }, recent: { id: "recent", label: { en: "Recent", de: "Zuletzt" } }, dialogTitle: { en: "Documents", de: "Dokumente" }, newName: { en: "New name", de: "Neuer Name" }, slider: "Slider" };
const html = `<!doctype html><html><head><meta charset="utf-8"></head><body><script>
const lang = navigator.language.startsWith('de') ? 'de' : 'en';
const title = lang === 'de' ? 'Dokumente' : 'Documents';
const newName = lang === 'de' ? 'Neuer Name' : 'New name';
const take = lang === 'de' ? 'Hier bearbeiten (vom anderen Tab übernehmen)' : 'Edit here (take over from the other tab)';
let mode = 'editor';
const get = () => JSON.parse(localStorage.getItem('state') || '{"id":"doc-1","name":"Initial","nodes":[],"owner":"first"}');
function save(s) { localStorage.setItem('state', JSON.stringify(s)); render(); }
function render() {
 const s = get(), mine = sessionStorage.getItem('tab') || 'first';
 if (mode === 'library') { document.body.innerHTML = '<section data-semio-document-library><li data-semio-document-id="'+s.id+'"><button data-semio-action="open">'+s.name+'</button></li></section>'; document.querySelector('[data-semio-action=open]').onclick=()=>{mode='viewer';render()}; return; }
 const viewer = mode === 'viewer' || (mine === 'first' && s.owner === 'second');
 document.body.innerHTML = '<div role="status" data-semio-save-state="'+(viewer?'browser-follower':'saved')+'">'+(viewer?'<button id="take">'+take+'</button>':'Saved')+'</div><div tabindex="0" style="width:100px;height:100px" data-surface-id="'+(viewer?'flow.view.main':'flow.play.main')+'"></div>';
 document.querySelector('[data-surface-id]').setAttribute('data-host-snapshot-json',JSON.stringify({widgets:s.nodes.map(id=>({id,kind:'slider'})),synapses:[]}));
 const button=document.querySelector('#take'); if(button)button.onclick=()=>{sessionStorage.setItem('tab','second');mode='editor';s.owner='second';save(s)};
}
window.mockCommand = (id) => {
 if(id==='new'){save({id:'doc-1',name:'Initial',nodes:[],owner:'first'});return;}
 const s=get(); const dialog=document.createElement('div');dialog.setAttribute('role','dialog');dialog.setAttribute('aria-label',title);
 dialog.innerHTML='<input aria-label="'+newName+'"><button data-document-open="'+s.id+'" aria-current="true">'+s.name+'</button>';document.body.append(dialog);
 dialog.querySelector('input').addEventListener('keydown',e=>{if(e.key==='Enter'){s.name=e.target.value;localStorage.setItem('state',JSON.stringify(s));dialog.querySelector('button').textContent=s.name;}});
};
window.mockInsert = () => { const s=get(),id='node-'+(s.nodes.length+1);s.nodes.push(id);save(s);return id; };
addEventListener('keydown',e=>{if(e.key==='Escape')document.querySelector('[role=dialog]')?.remove()});
addEventListener('storage',()=>render());
if(localStorage.getItem('state')) { sessionStorage.setItem('tab','second'); mode=location.search.includes('direct=1')?'viewer':'library'; }
render();
</script></body></html>`;

class StandInFlow {
  graph;
  constructor(readonly page: Page) { this.graph = page.locator('[data-surface-id="flow.play.main"][data-host-snapshot-json]'); }
  async open(origin: URL) { await this.page.goto(origin.href); }
  async command(_title: string, command: string) { await this.page.evaluate(id => (window as any).mockCommand(id), command); }
  async insert(_query: string) { return this.page.evaluate(() => (window as any).mockInsert() as string); }
  async snapshot() { return JSON.parse((await this.graph.getAttribute("data-host-snapshot-json"))!); }
}

test("the neutral two-tab fixture names actual localized controls", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  expect(fixture.takeover).toEqual(documentLibrary.definitions.Words.const.takeOver);
});

test("the diagnostic follows one document in a shared context and keeps takeover optional", async () => {
  fixture.timeouts.openMs = 3000; fixture.timeouts.followMs = 3000; fixture.timeouts.negativeMs = 100;
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    for (const [language, takeover, direct] of [["en", false, false], ["de", true, true]] as const) {
      const context = await browser.newContext({ locale: language });
      try {
        await context.route("http://flow-standin.test/**", route => route.fulfill({ contentType: "text/html", body: html }));
        const writer = new StandInFlow(await context.newPage()), seen: Page[] = [];
        const origin = new URL(`http://flow-standin.test/${direct ? "?direct=1" : ""}`);
        const result = await runTwoTabDiagnosticV1({ context, origin, language, writer, flowFor: page => new StandInFlow(page), observe: page => seen.push(page), words, takeover });
        expect(result.documentId).toBe("doc-1"); expect(result.nodes).toEqual(["node-1", "node-2"]);
        expect(result.takeoverNode).toBe(takeover ? "node-3" : undefined);
        expect(seen).toHaveLength(1);
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
}, 30000);
