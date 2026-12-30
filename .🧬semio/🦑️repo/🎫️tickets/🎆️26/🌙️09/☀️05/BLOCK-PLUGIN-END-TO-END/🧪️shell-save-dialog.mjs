export default async (b, [port]) => {
  const dir = (await import('node:os')).tmpdir() + '/';
  await b.size(1440, 900);
  await b.open(`http://localhost:${port}/block3d/`); await b.sleep(7000);
  const click = async (expr) => { const p = await b.evaluate(`(()=>{const e=${expr};if(!e)return null;const r=e.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2,(e.textContent||'').slice(0,40)]})()`); if (!p) return null; for (const type of ['mouseMoved','mousePressed','mouseReleased']) await b.send('Input.dispatchMouseEvent', { type, x: p[0], y: p[1], button: 'left', clickCount: 1 }); await b.sleep(1500); return p; };
  const key = async (k, code, vk) => { for (const type of ['keyDown','keyUp']) await b.send('Input.dispatchKeyEvent', { type, key: k, code, windowsVirtualKeyCode: vk }); await b.sleep(1500); };
  console.log('artifact', await click(`[...document.querySelectorAll('button[data-tab-id]')].find(x=>x.dataset.tabId.endsWith('artifact'))`));
  console.log('row', await click(`[...document.querySelectorAll('[role=treeitem]')].find(x=>x.textContent.includes('v0'))||[...document.querySelectorAll('*')].find(x=>!x.children.length&&x.textContent.includes('v0'))`));
  await key('Delete','Delete',46);
  console.log('rows', await b.evaluate(`[...document.querySelectorAll('*')].filter(x=>!x.children.length&&/ · v\\d+/.test(x.textContent)).length`));
  console.log('select', await click(`[...document.querySelectorAll('[data-slot=navbar] [data-slot=select-trigger]')][0]`));
  console.log('option', await click(`[...document.querySelectorAll('[role=option]')].find(x=>/Capsule|Nakagin/i.test(x.textContent))`));
  await b.sleep(2500);
  for (const [w,h] of [[1440,900],[375,812],[375,400]]) {
    await b.size(w,h); await b.sleep(1200);
    console.log(w,h, await b.evaluate(`(()=>{const d=document.querySelector('[role=alertdialog]');if(!d)return 'no dialog: '+document.body.innerText.slice(0,120);const r=d.getBoundingClientRect();return JSON.stringify({text:d.innerText,box:[Math.round(r.x),Math.round(r.y),Math.round(r.width),Math.round(r.height)],scroll:[d.scrollHeight,d.clientHeight,getComputedStyle(d).overflowY],buttons:[...d.querySelectorAll('button')].map(x=>{const q=x.getBoundingClientRect();const hit=document.elementFromPoint(q.x+q.width/2,q.y+q.height/2);return [x.textContent,Math.round(q.x),Math.round(q.y),Math.round(q.width),Math.round(q.height),x.contains(hit)?'clickable':'COVERED:'+(hit?.textContent||'').slice(0,20)]})})})()`));
    await b.shot(dir+`dlg-${w}x${h}.png`);
  }
};
