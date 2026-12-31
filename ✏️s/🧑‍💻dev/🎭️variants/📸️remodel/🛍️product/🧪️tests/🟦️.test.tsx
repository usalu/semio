import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import Ajv from "ajv";
import product from "../🔣️.json";
import fixture from "./tasks.json";
import { productOffersV1, productTabsV1, productTopStripsV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛍️product/🟦️.ts";
import { beginSpawnedJobV1, decodeSpawnedJobPreviewV1, cancelSpawnedJobV1, resetSpawnedJobsForTestsV1, spawnedJobsSnapshotV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/💼️job-ledger/🟦️.ts";
import { spawnedJobTasksV1, TaskManagerTasksPanel } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧵️TaskManager/🟦️.tsx";
import { uiI18n } from "@semio-tech/ui-react";
import { buildOsCommands } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { createFrameworkTaskManagerPanelTab } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/🟦️.tsx";
import { Layout } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🟦️.tsx";


afterEach(() => { cleanup(); resetSpawnedJobsForTestsV1(); });
it("offers canonical local Tasks while retaining the other exclusions", () => {
 expect(new Ajv().validate({type:"object",required:["offered","hidden","job"],properties:{offered:{type:"array",minItems:2,items:{type:"string"}},hidden:{type:"array",minItems:1,items:{type:"string"}},job:{type:"object"}}},fixture)).toBe(true);
 for (const id of fixture.offered) expect(productOffersV1(product,id),id).toBe(true);
 for (const id of fixture.hidden) expect(productOffersV1(product,id),id).toBe(false);
 const tabs = productTabsV1(product,[{id:"remodeling.run"},{id:"os.task-manager"},{id:"framework.chat"}]);
 expect(tabs.map(tab=>tab.id)).toEqual(["remodeling.run","os.task-manager"]);
 expect(productTopStripsV1(product,tabs,[]).start.map(tab=>tab.id)).toContain("os.task-manager");
});
it("keeps the canonical OS command in the palette", () => {
 const command = buildOsCommands([], [], false).find(item => item.id === "os.openTaskManager");
 expect(command?.inPalette).toBe(true);
 expect(productOffersV1(product, command!.id)).toBe(true);
});
it("opens the canonical Tasks tab in the mobile panel", () => {
 const tab = createFrameworkTaskManagerPanelTab(() => <div>Local tasks</div>);
 const tabs = productTabsV1(product, [tab]);
 const view = render(<Layout mobile canvas={<div />} mobilePanel={{visible:true,tabs}} />);
 const button = view.container.querySelector<HTMLButtonElement>('button[data-tab-id="os.task-manager"]')!;
 expect(button).toBeTruthy(); expect(button.tagName).toBe("BUTTON");
 expect(button.getAttribute("aria-label") || button.textContent).toBeTruthy();
 button.focus(); expect(document.activeElement).toBe(button);
});
it.each(["en","de"])("renders the real local job and routes its cancel in %s", async locale => {
 await uiI18n.changeLanguage(locale);
 const cancelled = vi.fn();
 const entry = beginSpawnedJobV1({...fixture.job,job:BigInt(fixture.job.job),cancel:cancelled});
 const phase = decodeSpawnedJobPreviewV1(new TextEncoder().encode(JSON.stringify({en:"Resizing the texture",de:"Textur wird verkleinert"})));
 entry.step(4,true,undefined,phase);
 await new Promise(resolve => setTimeout(resolve, 260));
 const controls = {onCancel:(task: {id:string})=>cancelSpawnedJobV1(task.id.slice(4)),onSuspend:()=>{},onResume:()=>{}};
 const view = render(<TaskManagerTasksPanel tasks={spawnedJobTasksV1(spawnedJobsSnapshotV1(), locale)} controls={controls} />);
 const row = view.container.querySelector('[data-semio-task-manager-task="job:remodel-1"]')!;
 expect(row.textContent).toContain("exportMeshFile");
 expect(row.textContent).toContain(locale === "de" ? "Textur wird verkleinert" : "Resizing the texture");
 expect(row.querySelector("[role=progressbar]")!.getAttribute("aria-valuenow")).toBeNull();
 const button = row.querySelector<HTMLButtonElement>('[data-semio-task-manager-cancel="job:remodel-1"]')!;
 expect(button.getAttribute("aria-label")).toBeTruthy(); fireEvent.click(button);
 expect(cancelled).toHaveBeenCalledTimes(1); expect(spawnedJobsSnapshotV1()[0]!.cancelling).toBe(true);
 fireEvent.click(button); expect(cancelled).toHaveBeenCalledTimes(1); entry.end();
});
