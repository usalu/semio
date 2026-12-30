const f=require("fs"),path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖨️print/🟦️.ts";
const before='            const view = frame.contentWindow;\n            if (!current() || view === null || typeof view.print !== "function") {';
const after='            const view = frame.contentWindow;\n            const images = frame.contentDocument?.querySelectorAll("img");\n            if (!images || images.length !== sources.length || Array.from(images).some((image, index) => !image.complete || image.naturalWidth <= 0 || image.naturalHeight <= 0 || image.getAttribute("src") !== sources[index])) {\n              finish(false);\n              return;\n            }\n            if (!current() || view === null || typeof view.print !== "function") {';
const source=f.readFileSync(path,"utf8");if(source.split(before).length!==2)throw Error("print image anchor must match once");
const next=source.replace(before,after);if(process.argv.includes("--apply"))f.writeFileSync(path,next);
console.log(JSON.stringify({matched:true,applied:process.argv.includes("--apply")}));
