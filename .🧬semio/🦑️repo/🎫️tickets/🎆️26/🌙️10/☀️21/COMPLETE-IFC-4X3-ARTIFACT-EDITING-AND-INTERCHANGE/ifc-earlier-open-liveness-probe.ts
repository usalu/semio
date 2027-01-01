/** 🧪 Builds an isolated short-deadline probe; this is not a release artifact. */
import assert from "node:assert/strict";
import {resolve,dirname} from "node:path";
import {updates as candidate} from "./ifc-earlier-open-liveness-overlay";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),root=dirname(app),helper=resolve(root,"ifc-worker-liveness.ts");
const text=candidate.get(helper)!;assert.equal(text.split("startup=120_000,private readonly idle=300_000").length,2);
const updates=new Map(candidate);updates.set(helper,text.replace("startup=120_000,private readonly idle=300_000,private readonly grace=5_000","startup=1500,private readonly idle=1500,private readonly grace=150"));
await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),scope:"ifc-earlier-open-liveness-short-test-only",updates,plan:[],planFile:"ifc-standalone-r999992-plan.json"});
