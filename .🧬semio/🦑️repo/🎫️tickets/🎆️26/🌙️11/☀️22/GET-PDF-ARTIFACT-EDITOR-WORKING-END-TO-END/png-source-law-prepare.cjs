const fs=require("node:fs");
const path=require("node:path");
const ticket=__dirname;
const source=path.join(ticket,"png-source-law");
const dest=path.join(ticket,"🗑️generated","png-source-law");
fs.mkdirSync(dest,{recursive:true});
const input=fs.readFileSync(path.join(source,"Cargo.toml"),"utf8");
const manifest=input.replace(/path = "([^"]+)"/g,(_,p)=>{
 const original=path.resolve(source,p);
 if(!fs.existsSync(original))throw Error(`missing path: ${original}`);
 return `path = "${path.relative(dest,original).split(path.sep).join("/")}"`;
});
fs.writeFileSync(path.join(dest,"Cargo.toml"),manifest);
console.log("Prepared isolated generated Cargo manifest; no Cargo command was run");
