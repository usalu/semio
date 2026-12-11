const assert = require("node:assert/strict");
const fs = require("node:fs");
const http = require("node:http");
const ts = require("typescript");
const [source, fixture] = process.argv.slice(2);
const tree = ts.createSourceFile(source, fs.readFileSync(source, "utf8"), ts.ScriptTarget.Latest, true);
const fn = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "installRuntimeAssets");
const code = ts.transpileModule(fn.getText(tree).replace(/^export /, ""), {compilerOptions: {target: ts.ScriptTarget.ES2022}}).outputText;
const {channels, assets} = JSON.parse(fs.readFileSync(fixture, "utf8"));
const files = assets.map(({channel,file}) => ({route: channels.find(entry=>entry.id===channel).route,file}));
const paths = new Set(files.map(({route,file}) => route+"/"+encodeURIComponent(file)));
const install = new Function("RUNTIME_ASSET_FILES",code+"\nreturn installRuntimeAssets;")(files);

async function check(mode) {
  const requestPaths = new Set();
  const closedPaths = new Set();
  const allOpened = Promise.withResolvers();
  const allClosed = Promise.withResolvers();
  const owner = new AbortController();
  const retired = new DOMException("retired renderer","AbortError");
  const mandatory = [...paths].at(-1);
  let failed;
  let installs = 0;
  const server = http.createServer((request,response) => {
    requestPaths.add(request.url);
    response.on("close",()=> {
      closedPaths.add(request.url);
      if(closedPaths.size===paths.size) allClosed.resolve();
    });
    if(mode==="mandatory-file"&&request.url===mandatory) failed=response;
    else {
      response.writeHead(200,{"content-length":8});
      response.write(Buffer.from([42]));
    }
    if(requestPaths.size===paths.size) allOpened.resolve();
  });
  await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
  let timeout;
  try {
    const deadline = new Promise((_resolve,reject) => {timeout = setTimeout(()=>reject(Error("loopback "+mode+" deadline")),5000);});
    const base="http://127.0.0.1:"+server.address().port+"/";
    const attempt=install({semioSetRuntimeAssets(){installs++;}},base,(url,signal)=>fetch(url,{signal}),owner.signal).then(()=>undefined,error=>error);
    await Promise.race([allOpened.promise,deadline]);
    if(mode==="owner-retired") owner.abort(retired);
    else {failed.writeHead(404,{"content-length":0});failed.end();}
    const error=await Promise.race([attempt,deadline]);
    if(mode==="owner-retired") assert.equal(error,retired);
    else assert.match(error.message,/runtime-assets: 404/);
    await Promise.race([allClosed.promise,deadline]);
    assert.deepEqual(closedPaths,paths);
    assert.equal(installs,0);
    console.log(mode,closedPaths.size,"closed connections;",installs,"installs");
  } finally {
    clearTimeout(timeout);
    server.closeAllConnections();
    await new Promise(resolve=>server.close(resolve));
  }
}
(async()=>{for(const mode of ["owner-retired","mandatory-file"])await check(mode);})().catch(error=>{console.error(error);process.exitCode=1;});
