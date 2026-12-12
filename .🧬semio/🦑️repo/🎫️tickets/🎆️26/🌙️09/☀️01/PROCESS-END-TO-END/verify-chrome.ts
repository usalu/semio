import { chromium } from "../../☀️15/DEV-PROCESS-REACT-E2E/browser-tooling";

const launch = chromium.launch.bind(chromium);
chromium.launch = async options => {
  const browser = await launch({ ...options, channel: "chrome" });
  const newPage = browser.newPage.bind(browser);
  browser.newPage = async pageOptions => {
    const page = await newPage(pageOptions);
    const goto = page.goto.bind(page);
    let first = true;
    page.goto = async (url, gotoOptions) => {
      const response = await goto(url, gotoOptions);
      if (first) {
        first = false;
        const artifact = page.getByRole("button", { name: "Artifact", exact: true });
        await artifact.waitFor({ state: "visible", timeout: 90000 });
        await artifact.click();
        await page.getByRole("button", { name: "Inspection", exact: true }).click();
      }
      return response;
    };
    return page;
  };
  return browser;
};
await import("../../☀️15/DEV-PROCESS-REACT-E2E/verify-browser.ts");
