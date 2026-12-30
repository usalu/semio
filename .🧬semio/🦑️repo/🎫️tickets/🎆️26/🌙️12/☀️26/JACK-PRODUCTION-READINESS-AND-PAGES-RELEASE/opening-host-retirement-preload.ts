import {readFileSync} from "node:fs";
import {openingHostRetirementV1} from "./opening-host-retirement-transform";
const selected=/\/🎭️actor\/📮️shard-client\/(?:🪪️exact-activation|📬️request-transport)\/🟦️\.ts$/u;
Bun.plugin({name:"opening-host-retirement",setup(build){build.onLoad({filter:selected},args=>({loader:"ts",contents:openingHostRetirementV1(args.path,readFileSync(args.path,"utf8"))}))}});
