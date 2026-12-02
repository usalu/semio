/** 🧬️ Contract: the code digest of a warden is the SHA-256 of the files the schema names (`Sources`), in order, and the program the loop starts (`Entry`) is one of them; both are data of the schema, not imports of the loop, so the compiler wrapper that reads the warden state does not seal the warden program with it.
 * @see ../../🧬️schema/🔣️.json
 * @see ../../🔁️loop/🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {HOST_WARDEN_ENTRY_V1,HOST_WARDEN_SOURCES_V1} from "../../🟦️.ts";
import {hostWardenCodeDigestV1} from "../../🔁️loop/🟦️.ts";

const python=testPythonV1()??Bun.which("python3")??"python3",decoder=new TextDecoder(),loop=fileURLToPath(new URL("../../🔁️loop/🟦️.ts",import.meta.url));

test("the code digest of a warden is the SHA-256 of the files the schema names, in order, and the program it starts is one of them",()=>{
 expect(HOST_WARDEN_SOURCES_V1).toEqual(schema.definitions.Sources.const);
 expect(HOST_WARDEN_ENTRY_V1).toBe(schema.definitions.Entry.const);
 expect(HOST_WARDEN_SOURCES_V1).toContain(HOST_WARDEN_ENTRY_V1);
 for(const path of HOST_WARDEN_SOURCES_V1)expect(existsSync(fileURLToPath(new URL(path,`file://${loop}`))),path).toBe(true);
 const done=Bun.spawnSync([python,"-I","-c","import hashlib,os,sys\nbase=os.path.dirname(sys.argv[1]);h=hashlib.sha256()\nfor path in sys.argv[2:]:\n h.update(open(os.path.normpath(os.path.join(base,path)),'rb').read())\nprint(h.hexdigest()[:16])",loop,...HOST_WARDEN_SOURCES_V1]);
 expect(decoder.decode(done.stderr)).toBe("");
 expect(decoder.decode(done.stdout).trim()).toBe(hostWardenCodeDigestV1());
});
