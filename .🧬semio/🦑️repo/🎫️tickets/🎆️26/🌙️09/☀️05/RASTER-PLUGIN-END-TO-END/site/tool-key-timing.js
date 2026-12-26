/** ⌨️ Paste into the page's console with the Artifact and History panels open, a selected pixel layer named Layer and the brush active: a tool key, then a stroke after 0, 50 and 200 ms; prints which stroke each trial recorded in the open History panel. */
(async () => {
  const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
  const key = (letter) => (document.activeElement && document.activeElement !== document.body ? document.activeElement : window).dispatchEvent(new KeyboardEvent("keydown", { key: letter, code: "Key" + letter.toUpperCase(), bubbles: true, cancelable: true }));
  const stroke = (y) => {
    const target = document.elementFromPoint(160, y);
    const send = (type, x, buttons) => target.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, pointerType: "mouse", isPrimary: true, button: type === "pointermove" ? -1 : 0, buttons, clientX: x, clientY: y, pressure: buttons ? 0.5 : 0 }));
    send("pointerdown", 160, 1);
    for (let step = 1; step <= 12; step++) send("pointermove", 160 + step * 25, 1);
    send("pointerup", 460, 0);
  };
  const recorded = () => document.body.innerText.match(/(Brush|Eraser|Pencil) stroke/g) ?? [];
  const results = [];
  let y = 180;
  for (const delay of [0, 50, 200]) {
    for (const [letter, expected] of [["e", "Eraser"], ["b", "Brush"]]) {
      if (document.body.innerText.includes("Select a pixel layer to edit")) {
        [...document.querySelectorAll("[role=treeitem] button")].find((button) => button.innerText.trim() === "Layer")?.click();
        await sleep(8000);
      }
      const before = recorded().length;
      key(letter);
      if (delay) await sleep(delay);
      stroke((y += 55));
      await sleep(12000);
      const after = recorded();
      results.push({ delay, key: letter, expected: expected + " stroke", got: after.length > before ? after[0] : "nothing" });
    }
  }
  console.log(JSON.stringify(results));
  return results;
})();
