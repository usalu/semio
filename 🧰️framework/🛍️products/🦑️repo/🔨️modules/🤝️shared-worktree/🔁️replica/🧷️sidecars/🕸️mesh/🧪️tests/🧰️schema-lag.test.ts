/** 🧰️ A mesh program whose schema copy lags behind it (no `managed` block, as a machine with a lagging tree holds) keeps to the system binaries instead of failing the provisioning round.
 * @see ../🟨️.mjs meshManagedExecutableV1 */
import {expect,test} from "bun:test";
import {meshBinaryCandidatesV1,meshManagedExecutableV1,meshPolicyV1} from "../🟨️.mjs";

test("without a managed block no managed executable exists and the candidates are the system ones",()=>{
 const lagging=Object.fromEntries(Object.entries(meshPolicyV1).filter(([key])=>key!=="managed"));
 expect(meshManagedExecutableV1(lagging,"sshd","windows")).toBeUndefined();
 expect(meshManagedExecutableV1(meshPolicyV1,"sshd","windows")).toBe("sshd.exe");
 expect(meshManagedExecutableV1(meshPolicyV1,"sshd","macos")).toBeUndefined();
 expect(meshBinaryCandidatesV1("sshd","windows","C:\\tools\\openssh",lagging)).toEqual(meshPolicyV1.binaries.sshd.windows);
});

/** 🖼️ A policy that lags behind the program (no `repositoryOwnedImages`, no `imageQuietMilliseconds`, as a machine with a lagging schema copy holds) retires no image and never throws `policy.repositoryOwnedImages.includes`.
 * @see ../🟨️.mjs meshRetireImagesV1 */
import {mkdtempSync,writeFileSync,existsSync,mkdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshRetireImagesV1} from "../🟨️.mjs";

test("a lagging disk policy retires no image and does not throw",()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-image-lag-")),image=join(directory,"l","fixed.dmg");
 mkdirSync(join(directory,"l"));writeFileSync(image,"x");
 const ports={free:()=>0,mounted:()=>false,cancelled:()=>false,spent:()=>false};
 const lagging=Object.fromEntries(Object.entries(meshPolicyV1.disk).filter(([key])=>!["repositoryOwnedImages","imageQuietMilliseconds"].includes(key)));
 expect(meshRetireImagesV1(directory,{roots:[image]},0,Date.now(),Date.now()+60_000,ports,lagging)).toEqual([]);
 expect(existsSync(image)).toBe(true);
 expect(meshRetireImagesV1(directory,{roots:[image]},0,Date.now(),Date.now()+60_000,ports).map(row=>row.state)).toEqual(["held"]);
});
