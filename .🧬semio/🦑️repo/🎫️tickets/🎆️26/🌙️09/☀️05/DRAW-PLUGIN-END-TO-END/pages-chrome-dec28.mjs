import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(resolve(process.argv[1]));
const { chromium } = require("playwright");
const launch = chromium.launch.bind(chromium);
chromium.launch = options => launch({ channel: "chrome", ...options });
