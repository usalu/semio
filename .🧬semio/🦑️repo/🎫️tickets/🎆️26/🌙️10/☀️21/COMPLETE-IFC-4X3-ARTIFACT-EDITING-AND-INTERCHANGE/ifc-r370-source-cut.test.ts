/** 🧪 Verifies the pinned predecessor as an all-or-nothing ordinary build input. */
import {expect,test} from "bun:test";
import {dirname,resolve} from "node:path";
import {captureR370Predecessor} from "./ifc-r370-source-cut.ts";
import {existsSync,readFileSync} from "node:fs";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {signedTexturePreviewUpdates} from "./ifc-texture-signed-overlay.ts";

const installed=captureR370Predecessor(path=>existsSync(path)?readFileSync(path,"utf8"):undefined);
const exact=installed??(await import("./ifc-standalone-r369-portable.ts")).updates;

test("signed texture successor reproduces over the authenticated ordinary source",()=>{
 const admitted=captureR370Predecessor(path=>exact.get(path));
 expect(admitted).toEqual(exact);
 const candidate=signedTexturePreviewUpdates(admitted!);
 expect([...candidate].filter(([path,text])=>text!==admitted!.get(path)).map(([path])=>path))
  .toEqual([resolve(dirname(appPath),"texture.ts")]);
 const altered=new Map(exact);altered.set(appPath,altered.get(appPath)!+"\n");
 expect(captureR370Predecessor(path=>altered.get(path))).toBeUndefined();
 altered.delete(appPath);
 expect(captureR370Predecessor(path=>altered.get(path))).toBeUndefined();
 const retired=resolve(dirname(appPath),"ifc-axis-aligned-advanced-cap.ts");
 expect(captureR370Predecessor(path=>path===retired?"reintroduced":exact.get(path))).toBeUndefined();
});
