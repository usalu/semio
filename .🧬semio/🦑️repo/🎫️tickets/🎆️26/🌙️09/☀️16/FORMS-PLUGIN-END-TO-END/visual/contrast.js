state.contrast = async (selector) => page.evaluate((selector) => {
  const canvas = document.createElement('canvas'); canvas.width = canvas.height = 1; const g = canvas.getContext('2d', { willReadFrequently: true });
  const rgba = (c) => { g.clearRect(0, 0, 1, 1); g.fillStyle = '#000'; g.fillStyle = c; g.fillRect(0, 0, 1, 1); return [...g.getImageData(0, 0, 1, 1).data].map((v, i) => i === 3 ? v / 255 : v); };
  const over = (top, under) => top.slice(0, 3).map((v, i) => v * top[3] + under[i] * (1 - top[3]));
  const background = (e) => { const stack = []; for (let p = e; p; p = p.parentElement) { const c = rgba(getComputedStyle(p).backgroundColor); if (c[3] > 0) stack.push(c); if (c[3] === 1) break; } let base = matchMedia('(prefers-color-scheme: dark)').matches ? [0, 17, 23] : [247, 243, 227]; for (const c of stack.reverse()) base = over(c, base); return base; };
  const lum = (c) => { const [r, gg, b] = c.map((v) => v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4); return 0.2126 * r + 0.7152 * gg + 0.0722 * b; };
  const worst = {};
  for (const e of document.querySelectorAll(selector + ' *')) {
    const text = [...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent.trim()).join('') || e.getAttribute('placeholder');
    const r = e.getBoundingClientRect(); if (!text || r.width < 2 || r.height < 2 || e.closest(':disabled,.sr-only')) continue;
    const bg = background(e); let opacity = 1; for (let p = e; p; p = p.parentElement) opacity *= Number(getComputedStyle(p).opacity);
    const fg = rgba(getComputedStyle(e).color); fg[3] *= opacity; const color = over(fg, bg);
    const [hi, lo] = [lum(color), lum(bg)].sort((a, b) => b - a); const ratio = Math.round((hi + 0.05) / (lo + 0.05) * 100) / 100;
    if (ratio < 4.5) worst[ratio + ' ' + e.tagName + ' ' + (e.getAttribute('data-slot') || '')] = text.slice(0, 30);
  }
  return worst;
}, selector);
