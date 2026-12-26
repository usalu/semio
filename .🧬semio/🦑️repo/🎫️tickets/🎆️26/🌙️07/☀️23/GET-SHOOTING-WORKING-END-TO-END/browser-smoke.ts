import { chromium } from "playwright";
const browser = await chromium.launch({executablePath: "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", headless: true, args: ["--enable-unsafe-swiftshader"]});
const page = await browser.newPage({viewport: {width: 1440, height: 900}});
const errors: string[] = [];
page.on("pageerror", error => errors.push(String(error)));
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
page.on("requestfailed", request => errors.push(`${request.url()}: ${request.failure()?.errorText}`));
try {
 const response = await page.goto("http://127.0.0.1:18743/", {waitUntil: "domcontentloaded", timeout: 60000});
 await page.waitForTimeout(10000);
 await page.getByRole("menuitem", {name:"File", exact:true}).click();
 const chooserPromise = page.waitForEvent("filechooser", {timeout: 10000});
 await page.getByText("Import 3D model…", {exact:true}).click();
 const chooser = await chooserPromise;
 await chooser.setFiles("/Users/ueli/Documents/3d-to-2d.semio-tech.com/mesh/🌱️metabolism/🏞️balconies/↗️slash/💥️capsule-with-balcony_slash_collider.glb");
 await page.waitForTimeout(5000);
 await page.screenshot({path: `${import.meta.dir}/🗑️generated/browser.png`});
 console.log("after import", await page.locator("body").innerText(), errors);
 await page.getByRole("button", {name:"Artifact", exact:true}).click(); console.log("ARTIFACT",await page.locator("body").innerText());
} finally { await browser.close(); }
