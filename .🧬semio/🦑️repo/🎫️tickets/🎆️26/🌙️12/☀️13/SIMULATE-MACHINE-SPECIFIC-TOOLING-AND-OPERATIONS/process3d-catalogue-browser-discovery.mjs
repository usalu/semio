import { chromium } from "playwright";
const browser = await chromium.launch({headless: true}).catch(error => {
    if (!String(error).includes("Executable doesn't exist")) throw error;
    return chromium.launch({channel: "chrome", headless: true});
});
try {
    const page = await browser.newPage({viewport: {width: 1440, height: 900}});
    await page.goto(process.argv[2]);
    await page.getByRole("button", {name: "Catalogue", exact: true}).waitFor({timeout: 30000});
    await page.getByText("Opening example Demo", {exact: false}).first().waitFor({state: "hidden", timeout: 180000});
    await page.getByText("No example", {exact: true}).first().waitFor({state: "hidden", timeout: 240000});
    await page.getByRole("button", {name: "Catalogue", exact: true}).click();
    await page.getByRole("button", {name: "wood", exact: true}).click();
    console.log("catalogue", (await page.locator("body").innerText()).slice(0, 2800));
    await page.getByRole("button", {name: "Workshop", exact: true}).click();
    await page.getByText("Circular Saw", {exact: true}).first().waitFor({timeout: 30000});
    const rows = await page.getByRole("button").allTextContents();
    console.log(JSON.stringify({buttons: rows.filter(text => /wood|timber|miter|catalogue|machine|search|add|stock/i.test(text)).slice(0, 60), excerpt: (await page.locator("body").innerText()).split("\n").slice(0,90)}));
} finally { await browser.close(); }
