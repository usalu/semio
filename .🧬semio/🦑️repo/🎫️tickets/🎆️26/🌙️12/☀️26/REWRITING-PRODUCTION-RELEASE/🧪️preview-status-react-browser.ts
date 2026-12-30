import { mkdir, rm } from "node:fs/promises";
import { resolve, join } from "node:path";
import { chromium, expect } from "@playwright/test";
const dir = join(import.meta.dirname, "🗑️generated", "preview-status");
const file = join(dir, "entry.ts");
const owner = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📐️layout-accessibility/🟦️.tsx");
const source = `import {createElement, useState} from "react"; import {createRoot} from "react-dom/client"; import {accessibilityAriaProps} from ${JSON.stringify(owner)};
function App(){const [value,setValue]=useState("Searching for matches…");const {props}=accessibilityAriaProps({live:"polite"},"preview");return createElement("div",null,createElement("p",{...props,"data-ui-node-key":"trinity-rewriting.after.status"},value),createElement("button",{onClick:()=>setValue("The working graph could not be read. The preview is unavailable.")},"Finish"));} createRoot(document.getElementById("root")).render(createElement(App));`;
await mkdir(dir,{recursive:true});
try {
 await Bun.write(file,source);
 const built=await Bun.build({entrypoints:[file],target:"browser",format:"iife",write:false,define:{"process.env.NODE_ENV":JSON.stringify("production")}});
 if(!built.success)throw Error(built.logs.map(row=>row.message).join("\n"));
 const browser=await chromium.launch({channel:"chrome",headless:true});
 try { const page=await browser.newPage();await page.setContent("<main id=root></main>");await page.addScriptTag({content:await built.outputs[0]!.text()});const status=page.locator("[data-ui-node-key=trinity-rewriting\\.after\\.status]");await expect(status).toHaveAttribute("aria-live","polite");await expect(status).toHaveText("Searching for matches…");await page.getByRole("button",{name:"Finish"}).click();await expect(status).toContainText("could not be read");console.log("React accessibility mapping preserves the live preview status across an update."); } finally {await browser.close();}
} finally {await rm(dir,{recursive:true,force:true});}
