"""📊️ Writes acceptance-grant-census.mjs beside itself: the acceptance walk with a served bridge.js that logs every Source receipt."""
import pathlib
kit = pathlib.Path(__file__).resolve().parent
text = (kit / "acceptance.mjs").read_text()
hook = r'''
  await context.route(address => address.href.includes("bridge.js"), async route => {
    const response = await route.fetch(), body = await response.text();
    const census = `\n  receive(receipt) {\n    const t = this.__census ??= { turns: 0, items: 0, copy: 0, cap: 0, rel: 0 }, s = receipt.spent; t.turns++; t.items += s.copiedItems; t.copy += s.copiedBytes; t.cap += s.retainedCapacityBytes; t.rel += s.releasedBytes;\n    if (s.copiedBytes > 1e6 || t.turns % 200 === 0 || this.__census.low !== this.lowWater) { console.log("[census]", JSON.stringify({ op: String(this.operation), turns: t.turns, turn: s, work: receipt.workUnitsSpent, total: t, left: this.retainedRemaining.maximumCopyBytes - s.copiedBytes, grant: receipt.input.grant.maximumCopyBytes })); t.low = this.lowWater; }`;
    await route.fulfill({ response, body: body.replace("const receipt = failure?.payload ?? failure;", "const receipt = failure?.payload ?? failure; console.log(\"[census] refused\", JSON.stringify({ grant: turn.input.grant, fuel: turn.budgetFuel, receipt }, (k, v) => typeof v === \"bigint\" ? String(v) : v));").replace("\n  receive(receipt) {", census).replace("\n  succeed(receipt, successor) {", "\n  succeed(receipt, successor) {\n    console.log(\"[census] succeed\", String(successor.operation), this.retainedRemaining.maximumCopyBytes);") });
  });
  const page = await context.newPage(),'''
anchor = "\n  const page = await context.newPage(),"
assert text.count(anchor) == 1
text = text.replace(anchor, hook, 1)
anchor = '  page.on("console", message => { if (message.type() === "error"'
assert text.count(anchor) == 1
text = text.replace(anchor, '  page.on("console", message => { if (message.text().startsWith("[census]") || message.text().includes("WorkLimit")) console.log(message.text().slice(0, 900)); });\n' + anchor, 1)
(kit / "acceptance-grant-census.mjs").write_text(text)
