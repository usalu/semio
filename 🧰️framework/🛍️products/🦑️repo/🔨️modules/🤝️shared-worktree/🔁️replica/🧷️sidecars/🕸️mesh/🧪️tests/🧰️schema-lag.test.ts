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
