const fs=require("node:fs"),path=require("node:path");
const loader=fs.readFileSync(path.join(__dirname,"navigation-browser.cjs"),"utf8").split('Function("require"')[0];
const source=Function("require","__dirname",loader+"return head+check")(require,__dirname);
const code=source.slice(0,source.indexOf(' const browser='))+'console.log("compiled graph styles",compiler.build(["min-h-11","w-full","max-w-full","grid"]).length); } run().catch(e=>{console.error(e.message.slice(0,350));process.exit(1)})';
Function("require",code)(require);
