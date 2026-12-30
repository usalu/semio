/** 🌸️ Open whole heads or alternate crown patches. A golden-ratio phase staggers adjacent specimens across bloom stages. */
export function floralDisplay(parts: number, crowns: boolean, specimen: number, progress: number, leaf: string, flower: string) {
  const capacity = crowns ? Math.ceil(parts / 2) : parts;
  const phase = (0.5 + specimen * 0.618033988749895) % 1;
  const open = Math.floor(capacity * progress + phase);
  const step = parts % 2 || crowns ? 2 : 1;
  const indices = Array.from({ length: open }, (_, k) => (specimen + step * k) % parts);
  const plan = !open ? leaf : open === parts ? flower : "#" + [1, 3, 5].map(i => {
    const a = parseInt(leaf.slice(i, i + 2), 16), b = parseInt(flower.slice(i, i + 2), 16);
    return Math.round(a + (b - a) * open / parts).toString(16).padStart(2, "0");
  }).join("");
  return { indices, plan };
}
