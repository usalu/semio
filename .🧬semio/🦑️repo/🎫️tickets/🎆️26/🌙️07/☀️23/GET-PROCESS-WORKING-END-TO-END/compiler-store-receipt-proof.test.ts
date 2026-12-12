import {test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {proveCargoTargetStoreBindingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🎯️target/🧪️tests/🟦️.ts";

/** 🧾️ Runs the compiler-store receipt proof of the cargo-build-lease suite on its own, since the suite function opens with an unrelated resource-lease proof. */
test("compiler store receipt survives relocation and refuses live foreign owners",async()=>{const root=mkdtempSync(join(tmpdir(),"csr-")),leases=join(root,"l");mkdirSync(leases);try{await proveCargoTargetStoreBindingV1(root,leases)}finally{rmSync(root,{recursive:true,force:true})}},280000);
