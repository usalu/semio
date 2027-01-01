import { firefox } from "playwright";
import { launchRasterFirefox } from "./raster-firefox-launch.ts";

const browser = await launchRasterFirefox(options => firefox.launch(options));
try {
  const page = await browser.newPage();
  await page.setContent("<button>Raster Firefox is ready</button>");
  if (await page.getByRole("button", { name: "Raster Firefox is ready" }).count() !== 1) throw Error("Firefox did not render the startup fixture");
  console.log(`Rendered startup fixture in Firefox ${browser.version()}`);
} finally {
  await browser.close();
}
