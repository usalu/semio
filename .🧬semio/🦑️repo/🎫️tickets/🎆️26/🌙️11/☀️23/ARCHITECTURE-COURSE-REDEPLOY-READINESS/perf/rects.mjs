import { open, sleep } from "./lib.mjs";
const [profile, origin, locale = "en"] = process.argv.slice(2);
const s = await open(profile, { origin, network: false, cpu: 1 });
await s.context.addInitScript(`localStorage.setItem("semio.course.architecture.introduced","true");localStorage.setItem("semio.course.architecture.preferences",JSON.stringify({locale:${JSON.stringify(locale)}}));`);
await s.goto(); await sleep(5000);
console.log(JSON.stringify(await s.page.evaluate(() => {
  const r = (e) => { const b = e.getBoundingClientRect(); const c = getComputedStyle(e); return { x: +b.x.toFixed(1), y: +b.y.toFixed(1), w: +b.width.toFixed(1), h: +b.height.toFixed(1), font: c.fontSize + "/" + c.lineHeight + " " + c.fontFamily.slice(0, 30), pad: c.padding, bg: c.backgroundColor }; };
  const q = (s) => [...document.querySelectorAll(s)].slice(0, 3).map(r);
  const h = document.querySelector(".course-page-header");
  return { nav: q("nav, [role=navigation], [data-slot=navbar]"), header: q(".course-page-header"), chip: q(".course-page-chip"), h1: q("h1"), caption: q(".course-page-caption"), headerParent: h ? [h.parentElement.className.slice(0,120), h.parentElement.tagName, h.className] : null, body: r(document.body), root: r(document.getElementById("root")), footer: q("[data-slot=footer], footer"), first: document.getElementById("root").innerHTML.slice(0, 600) };
}), null, 1));
await s.browser.close();
