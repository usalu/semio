const open2d = async (hash, wait = 90000) => {
  const t = Date.now();
  await page.goto("https://procedural.semio-tech.com/" + hash, { timeout: 60000 });
  return t;
};
