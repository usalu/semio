/** 🧮️ Runs `routes-cases.json` against whatever `fetch` and `count` it is given, in the test and in a page, and returns one line per failed expectation. */
export async function runRouteCases(cases, { fetch, count, quota }) {
  const failures = [];
  for (const [index, entry] of cases.entries()) {
    if (entry.standInOnly && !quota) continue;
    quota?.(Infinity);
    await fetch("/semio-backbone/start", { method: "POST" });
    const documentId = `${index}-${Date.now()}`;
    const address = (route = "", extra = "") => `/semio-backbone${route}?uri=${encodeURIComponent(`case:${index}`)}&documentId=${documentId}${extra}`;
    const here = { "": address(), attempt: address("", "&attempt=1") };
    const at = (route) => here[""].replace("/semio-backbone?", `/semio-backbone${route}?`);
    const save = (body) => fetch(here[""], { method: "PUT", body: new TextEncoder().encode(body) });
    const expect = (step, what, got, wanted) => wanted !== undefined && JSON.stringify(got) !== JSON.stringify(wanted) && failures.push(`${entry.name} / ${step}: ${what} is ${JSON.stringify(got)}, not ${JSON.stringify(wanted)}`);
    for (const [number, step] of entry.steps.entries()) {
      const label = `${number + 1} ${step.do}`;
      if (step.do === "save") expect(label, "status", (await save(step.body)).status, step.status);
      if (step.do === "saveBoth") expect(label, "status", (await Promise.all(step.bodies.map(save))).map((response) => response.status), [200, 200]);
      if (step.do === "read" || step.do === "load") {
        const response = await fetch(step.do === "load" ? here.attempt : here[""]);
        expect(label, "content", response.status === 204 ? null : await response.text(), step.is);
        expect(label, "set-aside count", Number(response.headers.get("x-semio-set-aside")), step.aside);
      }
      if (step.do === "opened" || step.do === "failed" || step.do === "cancelled") expect(label, "status", (await fetch(at(`/${step.do}`), { method: "POST" })).status, 204);
      if (step.do === "start") expect(label, "set aside", (await (await fetch("/semio-backbone/start", { method: "POST" })).json()).setAside, step.setAside);
      if (step.do === "aside") {
        const rows = await (await fetch(at("/aside"))).json();
        expect(label, "downloads", await Promise.all(rows.map(async (row) => (await fetch(at(`/aside/${row.sha256}`))).text())), step.holds);
      }
      if (step.do === "stored") expect(label, "stored copies", await count(new URL(here[""], "http://local").searchParams), step.copies);
      if (step.do === "quota") quota(step.documentBytes, new URL(here[""], "http://local").searchParams);
    }
  }
  return failures;
}
