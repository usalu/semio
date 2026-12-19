import { measure, played, launch, introduction, counts, screens } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const vps = [{ name: "390x844", width: 390, height: 844, class: "phone" }, { name: "1440x900", width: 1440, height: 900, class: "desktop" }];
const browser = await launch();
const axeSum = { fail: 0, oursPassAxeFail: 0, axePassOursFail: 0, judged: 0 };
let total = 0, judged = 0, axe = 0, findings = [];
for (const vp of vps) for (const scheme of ["light", "dark"]) {
  const found = await measure(browser, vp, scheme);
  for (const e of found) { total += e.contrastCount; judged += e.judged; axe += e.axe ? 1 : 0; if (e.axe) { axeSum.fail += e.axe.axeFail; axeSum.oursPassAxeFail += e.axe.axeFailOursPass; axeSum.axePassOursFail += e.axe.axePassOursFail; axeSum.judged += e.axe.judged; } if (e.contrastCount) findings.push(`${vp.name} ${scheme} ${e.screen}: ${e.contrast.join(" | ")}`); if (counts(e)) console.log(vp.name, scheme, e.screen, counts(e)); }
  console.log(vp.name, scheme, "screens", found.length, "judged", found.reduce((s, e) => s + e.judged, 0), "contrast", found.reduce((s, e) => s + e.contrastCount, 0), "axe", found.some((e) => e.axe) ? "ran" : "absent");
}
console.log("AXE", JSON.stringify(axeSum));
console.log("TOTAL contrast findings", total, "judged", judged, "axeScreens", axe); console.log(findings.join("\n"));
await browser.close();
