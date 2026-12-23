/** 🔤️ Why a format button's label has no width. */
export default async (j: any) => j.page.evaluate(() => {
  const button = document.querySelector('[id$="/bold"]')!;
  const lines = [button.innerHTML];
  for (const e of button.querySelectorAll("*")) { const s = getComputedStyle(e), b = e.getBoundingClientRect(); lines.push(`${e.tagName} ${Math.round(b.width)}x${Math.round(b.height)} display ${s.display} position ${s.position} width ${s.width} minw ${s.minWidth} contain ${s.contain} overflow ${s.overflow} container ${s.containerType} flex ${s.flex} font ${s.fontSize}`); }
  const s = getComputedStyle(button);
  lines.push(`button padding ${s.paddingLeft} ${s.paddingRight} width ${s.width} grid ${getComputedStyle(button.parentElement!).gridTemplateColumns} parent width ${getComputedStyle(button.parentElement!).width}`);
  return lines.join("\n");
});
