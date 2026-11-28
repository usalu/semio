/** 🏭️ Generates the grant record codec into the staged tree from the staged schema, with the imports and the regeneration command of its live location. */
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {persistedRecordCodecTextV1} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/💾️persistence/🏭️generate/🟦️.ts";

const live=join(import.meta.dir,"../../../../../../.."),stage=join(import.meta.dir,"stage-grant-record/tree"),owner="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity";
const schemaPath=`${owner}/🧬️schema/🔣️.json`,codecPath=`${owner}/💾️grant-record/🤖️generated/🟦️.ts`;
const {expected}=persistedRecordCodecTextV1(JSON.parse(readFileSync(join(stage,schemaPath),"utf8")),"GrantRecord",join(live,schemaPath),join(live,codecPath));
mkdirSync(dirname(join(stage,codecPath)),{recursive:true});writeFileSync(join(stage,codecPath),expected);
