/** 🧾️ The notice of a failed provisioning round names the frame where it broke, so a peer reading `mesh.json` sees the file and line instead of guessing.
 * @see ../🟨️.mjs healFailureTextV1 */
import {expect,test} from "bun:test";
import {healFailureTextV1} from "../🟨️.mjs";

test("the failure text carries the message and the first file frame below the replica module, bounded to 300 characters",()=>{
 const error=new TypeError("undefined is not an object (evaluating 'policy.managed.executables')");
 error.stack=`TypeError: ${error.message}\n    at meshBinaryCandidatesV1 (/Users/u/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs:112:26)\n    at main (x.mjs:1:1)`;
 expect(healFailureTextV1(error)).toBe("undefined is not an object (evaluating 'policy.managed.executables') @ meshBinaryCandidatesV1 (🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs:112:26)");
 expect(healFailureTextV1("plain")).toBe("plain");
 expect(healFailureTextV1(new Error("x".repeat(400))).length).toBe(300);
});
