import config from "./vitest-interpreter.config";
import {resolve} from "node:path";
const ui = resolve(import.meta.dirname, "../../../../../../../🧰️framework/🔨️modules/🖱️ui");
export default {
  ...config,
  plugins: [{
    name: "measure-composite-inputs",
    transform(source:string,id:string) {
      if(!id.includes("🪪️container-node-ids")) return;
      return `import {launchChromium} from "${ui}/🧪️tests/🌐️chromium-launch/🟦️.ts";
        import {compile} from "@tailwindcss/node";
        import {readFileSync} from "node:fs";
        async function measure(markup,snapshot) {
          const base="${ui}/🎨️styling/🖌️ui";
          const compiler=await compile(readFileSync(base+"/🎨️.css","utf8"),{base,onDependency(){}});
          const css=compiler.build([...markup.matchAll(/class="([^"]*)"/g)].flatMap(m=>m[1].split(" ")))+readFileSync("${ui}/🌐️globals/🎨️.css","utf8");
          const browser=await launchChromium();
          try{
            const page=await browser.newPage();
            await page.setContent('<!doctype html><html lang="en"><style>'+css+'</style><body>'+markup+'</body></html>');
            for(const width of [160,480]){
              await page.setViewportSize({width,height:360});
              await page.evaluate(({surface,width})=>{
                const rect=id=>document.querySelector('[data-ui-node-id="'+id+'"]').getBoundingClientRect();
                const frame=rect(0);
                if (frame.width!==width || document.documentElement.scrollWidth>width) throw Error(surface+" overflows");
                for(const node of document.querySelectorAll("[data-ui-node-id]")){
                  const box=node.getBoundingClientRect();
                  if(box.width<=0 || box.height<=0 || box.left<0 || box.right>width) throw Error(surface+" hides a control");
                }
                const join=(a,b,horizontal)=>{
                  const x=rect(a),y=rect(b);
                  const seam=horizontal? y.left-x.right:y.top-x.bottom;
                  if(Math.abs(seam)>1 || (horizontal?x.top!==y.top:x.left!==y.left)) throw Error(surface+" separated by "+seam);
                };
                if(surface.endsWith("vector-input")) join(1,3,width===480);
                else if(surface.endsWith("reference-list")) {
                  join(1,4,false);
                  join(2,3,true);
                  join(5,6,false);
                } else join(1,2,false);
              },{surface:snapshot.surface,width});
            }
          }finally{await browser.close()}
        }
      `+source.replace("for (const item of snapshot.nodes)", "await measure(view.container.innerHTML,snapshot);for (const item of snapshot.nodes)");
    }
  }]
};
