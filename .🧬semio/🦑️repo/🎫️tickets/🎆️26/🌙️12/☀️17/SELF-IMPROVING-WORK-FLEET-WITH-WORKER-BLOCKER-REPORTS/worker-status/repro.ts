/** 🧫️ Reproduces the ProgramArguments of the worker-status agent after the program choice: the topology definition, then `withWorkerStatusProgramV1`. */
import {withWorkerStatusProgramV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🍎️macos/🟦️.ts";
import {hostProgramV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🟨️.mjs";
const args=hostProgramV1(["/usr/local/bin/repo","./script.ts","serve"],"/Users/w");
const plist=`<key>ProgramArguments</key><array>${args.map(a=>`<string>${a}</string>`).join("")}</array>`;
console.log(withWorkerStatusProgramV1(plist,"/Users/w/.local/share/semio/launcher/bin/repo").match(/<string>[^<]*<\/string>/gu)?.join("\n"));
