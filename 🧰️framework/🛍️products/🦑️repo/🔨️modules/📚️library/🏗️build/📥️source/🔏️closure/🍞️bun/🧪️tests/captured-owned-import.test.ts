import {test,expect} from "bun:test";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,scriptResourceProcessEnvironmentV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {captureCompilerBuildSourceClosureV1} from "../../🏗️compiler/🟦️.ts";
import {buildSourceClosureTextV1,buildSourceClosureStreamLoaderV1} from "../../🟦️.ts";
import {capturedLoaderArgumentsV1} from "../🚚️launch/🟨️.mjs";
import {relative} from "node:path";
import {derivedV1,publishedV1} from "../../🧪️tests/🗃️contents/🟦️.ts";
import {createHash} from "node:crypto";
import {fileURLToPath} from "node:url";

test("actual captured loader gives a tiny runner the issued source selection",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:captured-dev",maximumElapsedMilliseconds:20000},{},Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"test:captured-dev",0),root=process.cwd(),entry=relative(root,fileURLToPath(new URL("./captured-dev-tiny.ts",import.meta.url)));
  const snapshot=await captureCompilerBuildSourceClosureV1(root,entry,original,control),publication=buildSourceClosureTextV1(snapshot);
  await runOwnedCommand(process.execPath,capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[publication.sha256]),root,"test:captured-dev",10000,{control,signal:control.signal,env:{...scriptResourceProcessEnvironmentV1(control,process.env),...publishedV1(snapshot)},auxiliaryInput:{version:1,text:publication.text}});
 });
});

test("the captured owner can load its declared installed entry",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:declared",maximumElapsedMilliseconds:20000},{},Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"test:declared",0),root=process.cwd(),entry=relative(root,fileURLToPath(new URL("./captured-owner.ts",import.meta.url)));
  const snapshot=await captureCompilerBuildSourceClosureV1(root,entry,original,control),publication=buildSourceClosureTextV1(snapshot);
  await runOwnedCommand(process.execPath,capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[publication.sha256]),root,"test:declared",10000,{control,signal:control.signal,env:{...scriptResourceProcessEnvironmentV1(control,process.env),...publishedV1(snapshot)},auxiliaryInput:{version:1,text:publication.text}});
 });
});

test("a missing captured target names its importer, specifier and target",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:missing-target",maximumElapsedMilliseconds:20000},{},Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"test:missing-target",0),root=process.cwd(),entry=relative(root,fileURLToPath(new URL("./captured-dev-tiny.ts",import.meta.url)));
  const snapshot=await captureCompilerBuildSourceClosureV1(root,entry,original,control),files=snapshot.files.map(row=>row.path===entry?{...row,imports:{...row.imports,"./missing.ts":"missing.ts"}}:row),shown=derivedV1(snapshot,files),publication=buildSourceClosureTextV1(shown);
  try{await runOwnedCommand(process.execPath,capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[publication.sha256]),root,"test:missing-target",10000,{control,signal:control.signal,env:{...scriptResourceProcessEnvironmentV1(control,process.env),...publishedV1(shown)},auxiliaryInput:{version:1,text:publication.text}});throw Error("Missing captured target was accepted");}catch(error){const tail=String((error as {tail?:string}).tail);expect(tail).toContain("Closed-captured-resolution-target-required");expect(tail).toContain(entry);expect(tail).toContain("./missing.ts");expect(tail).toContain("missing.ts");}
 });
});

test("a different captured owner cannot import an undeclared absolute installed path",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:undeclared",maximumElapsedMilliseconds:20000},{},Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"test:undeclared",0),root=process.cwd(),entry=relative(root,fileURLToPath(new URL("./captured-owner.ts",import.meta.url)));
  const snapshot=await captureCompilerBuildSourceClosureV1(root,entry,original,control),path=fileURLToPath(import.meta.resolve("typescript")),bytes=Buffer.from("export async function probe(){await import("+JSON.stringify(path)+");}"),files=snapshot.files.map(row=>row.path.endsWith("captured-other.ts")?{...row,sha256:createHash("sha256").update(bytes).digest("hex"),size:bytes.length,imports:{}}:row);
  const shown=derivedV1(snapshot,files,new Map([[createHash("sha256").update(bytes).digest("hex"),bytes]])),publication=buildSourceClosureTextV1(shown);
  try{await runOwnedCommand(process.execPath,capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[publication.sha256]),root,"test:undeclared",10000,{control,signal:control.signal,env:{...scriptResourceProcessEnvironmentV1(control,process.env),...publishedV1(shown)},auxiliaryInput:{version:1,text:publication.text}});throw Error("Undeclared absolute import was accepted");}catch(error){expect(String((error as {tail?:string}).tail)).toContain('"declared":false');}
 });
});

test("captured JSX and TSX execute using their authored syntax", async () => {
  const { readFile } = await import("node:fs/promises");
  const { default: ts } = await import("typescript");
  for (const fileName of ["captured-jsx.jsx", "captured-tsx.tsx"]) {
    const source = await readFile(new URL("./" + fileName, import.meta.url), "utf8");
    const oracle = ts.transpileModule(source, { fileName, reportDiagnostics: true, compilerOptions: { jsx: ts.JsxEmit.ReactJSX, target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext } });
    expect(oracle.diagnostics).toEqual([]);
    expect(oracle.outputText).toContain(fileName.endsWith(".tsx") ? 'h("span"' : "react/jsx-runtime");
  }
  await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "test:captured-jsx", maximumElapsedMilliseconds: 20000 }, {}, Date.now()), async original => {
    const control = createIssuedResourceControlV1(original, "test:captured-jsx", 0), root = process.cwd();
    const entry = relative(root, fileURLToPath(new URL("./captured-tsx.tsx", import.meta.url)));
    const snapshot = await captureCompilerBuildSourceClosureV1(root, entry, original, control);
    const jsx = snapshot.files.find(row => row.path.endsWith("captured-jsx.jsx"));
    expect(jsx?.imports["react/jsx-runtime"]).toMatch(/^installed:react@/u);
    const publication = buildSourceClosureTextV1(snapshot);
    await runOwnedCommand(process.execPath, capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1, [publication.sha256]), root, "test:captured-jsx", 10000, { control, signal: control.signal, env: { ...scriptResourceProcessEnvironmentV1(control, process.env), ...publishedV1(snapshot) }, auxiliaryInput: { version: 1, text: publication.text } });
  });
});

test("captured Bun refuses a missing or mismatched JSX compiler marker", async () => {
  const marker = "semio:compiler/typescript";
  await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "test:jsx-proof", maximumElapsedMilliseconds: 20000 }, {}, Date.now()), async original => {
    const control = createIssuedResourceControlV1(original, "test:jsx-proof", 0), root = process.cwd();
    const entry = relative(root, fileURLToPath(new URL("./captured-tsx.tsx", import.meta.url)));
    const snapshot = await captureCompilerBuildSourceClosureV1(root, entry, original, control);
    for (const [value, message] of [
      [undefined, "Admitted-JSX-compiler-identity-required"],
      ["installed:typescript@0.0.0+" + "a".repeat(43), "Captured TypeScript compiler identity differs"],
    ] as const) {
      const shown = derivedV1(snapshot, snapshot.files.map(row => {
        if (row.path !== entry) return row;
        const imports = { ...row.imports };
        if (value === undefined) delete imports[marker];
        else imports[marker] = value;
        return { ...row, imports };
      }));
      const publication = buildSourceClosureTextV1(shown);
      const run = runOwnedCommand(process.execPath, capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1, [publication.sha256]), root, "test:jsx-proof", 10000, { control, signal: control.signal, env: { ...scriptResourceProcessEnvironmentV1(control, process.env), ...publishedV1(shown) }, auxiliaryInput: { version: 1, text: publication.text } });
      await expect(run).rejects.toHaveProperty("tail", expect.stringContaining(message));
    }
  });
});

test("captured Bun resolves a declared-absent dynamic package only when the import runs", async () => {
  const request = "typescript/lib/typescript.js?url";
  await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "test:deferred-installed", maximumElapsedMilliseconds: 20000 }, {}, Date.now()), async original => {
    const control = createIssuedResourceControlV1(original, "test:deferred-installed", 0), root = process.cwd();
    const entry = relative(root, fileURLToPath(new URL("./captured-dev-tiny.ts", import.meta.url)));
    const snapshot = await captureCompilerBuildSourceClosureV1(root, entry, original, control);
    const bytes = Buffer.from('export async function runCapturedBuildSourceV1(args){if(args[0]==="open")await import('+JSON.stringify(request)+');}');
    const sha256 = createHash("sha256").update(bytes).digest("hex");
    const files = snapshot.files.map(row => row.path === entry ? { ...row, sha256, size: bytes.length, imports: { [request]: "installed:typescript@absent" } } : row);
    const shown = derivedV1(snapshot, files, new Map([[sha256, bytes]])), publication = buildSourceClosureTextV1(shown);
    const launch = (...args: string[]) => runOwnedCommand(process.execPath, capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1, [publication.sha256, ...args]), root, "test:deferred-installed", 10000, { control, signal: control.signal, env: { ...scriptResourceProcessEnvironmentV1(control, process.env), ...publishedV1(shown) }, auxiliaryInput: { version: 1, text: publication.text } });
    await launch();
    await expect(launch("open")).rejects.toHaveProperty("tail", expect.stringContaining(request));
  });
});
