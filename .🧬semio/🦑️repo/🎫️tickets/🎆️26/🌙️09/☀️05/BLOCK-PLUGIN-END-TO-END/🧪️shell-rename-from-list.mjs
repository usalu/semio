export default async (b, [port]) => {
  const dir = (await import('node:os')).tmpdir() + '/';
  await b.size(1440, 900);
  await b.open(`http://localhost:${port}/block3d/`); await b.sleep(7000);
  const click = async (expr) => { const p = await b.evaluate(`(()=>{const e=${expr};if(!e)return null;const r=e.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2,(e.textContent||e.getAttribute('aria-label')||'').slice(0,60)]})()`); if (!p) return null; for (const type of ['mouseMoved','mousePressed','mouseReleased']) await b.send('Input.dispatchMouseEvent', { type, x: p[0], y: p[1], button: 'left', clickCount: 1 }); await b.sleep(1500); return p[2]; };
  console.log(await click(`[...document.querySelectorAll('button,[role=menuitem]')].find(x=>x.textContent.trim()==='File')`));
  console.log(await click(`[...document.querySelectorAll('[role=menuitem]')].find(x=>/^\\d?Save/.test(x.textContent))`)); await b.sleep(3000);
  console.log(await click(`[...document.querySelectorAll('button,[role=menuitem]')].find(x=>x.textContent.trim()==='File')`));
  console.log(await click(`[...document.querySelectorAll('[role=menuitem]')].find(x=>x.textContent.includes('Recent Documents'))`));
  await b.sleep(2000);
  const state = () => b.evaluate(`(()=>{const d=[...document.querySelectorAll('[role=dialog]')].pop();return JSON.stringify({dialog:d?.innerText.slice(0,300)??null,buttons:d?[...d.querySelectorAll('button,input')].map(x=>x.getAttribute('aria-label')||x.value||x.textContent.slice(0,40)):[],bar:document.querySelector('[data-semio-document-name]')?.textContent,title:document.title})})()`);
  console.log(await state());
  console.log(await click(`[...document.querySelectorAll('[role=dialog] button')].find(x=>/^Rename/.test(x.getAttribute('aria-label')||x.textContent))`));
  console.log(await state());
  await b.send('Input.insertText', { text: 'Halle' });
  for (const type of ['keyDown','keyUp']) await b.send('Input.dispatchKeyEvent', { type, key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13, text: type==='keyDown'?'\r':undefined });
  await b.sleep(2500);
  console.log(await state());
  await b.shot(dir+'ren.png');
  for (const l of ['DE']) { await b.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='${l}')?.click()`); await b.sleep(3000); console.log(l, await state()); }
};
