import { expect, it } from 'vitest';
const base = `${process.cwd()}/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary`;
it('links the real shell library and keeps shell roots independent', async () => {
  const { documentsForShellV1 } = await import(`${base}/🪝️shell/🟦️.tsx`);
  const a = {}, b = {};
  expect(documentsForShellV1(a)).toBe(documentsForShellV1(a));
  expect(documentsForShellV1(a)).not.toBe(documentsForShellV1(b));
});
