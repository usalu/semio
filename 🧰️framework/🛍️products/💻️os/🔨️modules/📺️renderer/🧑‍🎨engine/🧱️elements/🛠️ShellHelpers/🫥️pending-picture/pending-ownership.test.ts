import {afterEach,expect,test,vi} from "vitest";
import {createPendingPicturesV1,decodePendingPictureV1} from "./🟦️.ts";
import rows from "./🧪️tests/ownership.json";
import cancellations from "./🧪️tests/cancellation.json";
afterEach(()=>vi.unstubAllGlobals());
for(const row of rows)test(row.name,async()=>{
 let current=row.name!=="before-header";
 const head=new Uint8Array(24),view=new DataView(head.buffer);view.setUint32(0,0x89504e47);view.setUint32(16,400);view.setUint32(20,200);
 const header=Promise.withResolvers<ArrayBuffer>(),bitmap=Promise.withResolvers<ImageBitmap>(),close=vi.fn(),file=new File([head],"test.png",{type:"image/png"});
 const slice=vi.fn(()=>({arrayBuffer:()=>header.promise}) as Blob);file.slice=slice;
 const create=vi.fn(()=>bitmap.promise);vi.stubGlobal("createImageBitmap",create);
 const result=decodePendingPictureV1(file,()=>current);
 if(row.name==="during-header")current=false;
 header.resolve(head.buffer);await Promise.resolve();await Promise.resolve();
 if(row.name==="during-bitmap")current=false;
 bitmap.resolve({width:200,height:100,close} as unknown as ImageBitmap);
 const decoded=await result;
 expect(slice).toHaveBeenCalledTimes(row.header);expect(create).toHaveBeenCalledTimes(row.bitmap);expect(close).toHaveBeenCalledTimes(row.close);expect(Boolean(decoded)).toBe(row.result);
 if(decoded)expect([decoded.width,decoded.height]).toEqual([400,200]);
});

for (const row of cancellations) test(`cancels only the exact ${row.name}`, () => {
  const store = createPendingPicturesV1(), abort = vi.fn(), otherAbort = vi.fn();
  const base = { owner: "owner", name: "photo.png", width: 0, height: 0, image: null };
  let current = true;
  const entry = store.begin({ ...base, current: () => current, cancel: abort });
  store.begin({ ...base, current: () => true, cancel: otherAbort });
  const click = store.visible(base.owner)[0]!.cancel;
  current = row.current;
  if (row.dropped) entry.drop();
  for (let attempt = 0; attempt < row.clicks; attempt++) click();
  expect(abort).toHaveBeenCalledTimes(row.abort);
  expect(otherAbort).not.toHaveBeenCalled();
  expect(store.visible(base.owner)).toHaveLength(1);
});

test("a hidden document cannot cancel its transfer through an old button", () => {
  const store = createPendingPicturesV1(), abort = vi.fn();
  const hideFirst = store.see("owner", "first");
  const entry = store.begin({ owner: "owner", name: "photo.png", current: () => true, width: 0, height: 0, image: null, cancel: abort });
  const click = store.visible("owner")[0]!.cancel;
  const hideSecond = store.see("owner", "second");
  hideFirst();
  click();
  expect(abort).not.toHaveBeenCalled();
  expect(store.visible("owner")).toEqual([]);
  entry.drop();
  hideSecond();
});
