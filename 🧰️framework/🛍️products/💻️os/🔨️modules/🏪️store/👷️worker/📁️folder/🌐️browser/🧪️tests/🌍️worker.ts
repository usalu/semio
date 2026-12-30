import "./🌍️page.ts";
self.onmessage=async()=>{const f=(globalThis as any).folderFixture;postMessage({status:await f.write(),read:await f.read(),route:await f.staticRoute()});};
