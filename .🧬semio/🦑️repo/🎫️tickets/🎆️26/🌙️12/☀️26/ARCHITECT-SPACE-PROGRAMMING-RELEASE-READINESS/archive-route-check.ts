import assert from "node:assert/strict";
const { routeArchiveDeliveryV1 } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️archive-routing/🟦️.ts");
for (const path of ["catalog", "observer", "identity", "mounted", "throws"]) {
  const receipts: string[] = [], calls: string[] = [];
  const run = () => routeArchiveDeliveryV1({
    catalog: path === "catalog", identity: path === "identity",
    observe: () => { calls.push("observe"); if (path === "throws") throw new Error("observer failed"); return path === "observer"; },
    onCatalog: () => calls.push("catalog"), onIdentity: () => calls.push("identity"),
    onDocument: () => { calls.push("mounted"); }, receipt: (status: string) => receipts.push(status),
  });
  if (path === "throws") assert.throws(run); else run();
  assert.deepEqual(receipts, path === "mounted" ? [] : ["unavailable"]);
  assert.ok(calls.includes(path === "throws" || path === "observer" ? "observe" : path));
}
console.log("archive routing: five paths passed");
