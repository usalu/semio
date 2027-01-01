/** 🔬 Strictly checks the isolated quarter-turn source over the R370 candidate. */
import {dirname,resolve} from "node:path";
import {quarterTurnTextureUpdates} from "./ifc-texture-quarter-turn-overlay";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),root=dirname(app);
await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),scope:"ifc-quarter-turn-experiment",updates:quarterTurnTextureUpdates,plan:[],planFile:"ifc-standalone-r999991-plan.json"});
