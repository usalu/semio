import { checkWgpuBrowserClosure, generateWgpuBrowserClosure } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🔭️browser-closure/🟦️.ts";
const mode = process.argv[2];
if (mode === "check") await checkWgpuBrowserClosure(process.cwd());
else if (mode === "write") console.log(JSON.stringify(await generateWgpuBrowserClosure(process.cwd())));
else throw Error("Select check or write");
