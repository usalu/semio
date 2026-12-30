import {expect,test} from "bun:test";
import {mkdir,mkdtemp,rm,unlink,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {verifyDwgCheckout} from "./verify-dwg-checkout.mjs";

const generated = fileURLToPath(new URL("🗑️generated/",import.meta.url));
const release = "abcdef012345";
const payload = {
  "index.html":"Previewed root",
  "404.html":"Previewed fallback",
  ".nojekyll":"",
  "semio-site.json":JSON.stringify({release}),
  "r/abcdef012345/semio-boot.js":"export const release = 'abcdef012345';",
};
const evidence=Object.entries(payload).map(([path,text])=>({
  path,
  bytes:Buffer.byteLength(text),
  sha256:new Bun.CryptoHasher("sha256").update(text).digest("hex"),
}));

/** 🧪️ Creates an isolated synthetic publication using independent file digest generation. */
async function inCheckout(check:(target:string)=>Promise<void>) {
  await mkdir(generated,{recursive:true});
  const target=await mkdtemp(join(generated,"checkout-"));
  try {
    await mkdir(join(target,".git"));
    await writeFile(join(target,"CNAME"),"dwg.semio-tech.com\n");
    await writeFile(join(target,"README.md"),"Domain checkout");
    for (const [path,text] of Object.entries(payload)) {
      const file=join(target,path);
      await mkdir(dirname(file),{recursive:true});
      await writeFile(file,text);
    }
    await writeFile(join(target,".static-site.json"),JSON.stringify({version:1,host:"dwg.semio-tech.com",release,files:evidence}));
    await check(target);
  } finally {await rm(target,{recursive:true,force:true});}
}

test("all installed assets match the versioned DWG receipt",()=>inCheckout(async target=>{
  expect(await verifyDwgCheckout(target)).toEqual({host:"dwg.semio-tech.com",release,files:5});
}));

test("the checker rejects same-length changed bytes",()=>inCheckout(async target=>{
  await writeFile(join(target,"index.html"),"Different root");
  await expect(verifyDwgCheckout(target)).rejects.toThrow("Installed bytes changed: index.html");
}));

test("the checker rejects a missing installed asset",()=>inCheckout(async target=>{
  await unlink(join(target,"404.html"));
  await expect(verifyDwgCheckout(target)).rejects.toThrow("Installed files missing: 404.html");
}));

test("the checker rejects an unowned nested file",()=>inCheckout(async target=>{
  await writeFile(join(target,"r",release,"README.md"),"Protected names apply at the root");
  await expect(verifyDwgCheckout(target)).rejects.toThrow("Unowned installed entry: r/abcdef012345/README.md");
}));
