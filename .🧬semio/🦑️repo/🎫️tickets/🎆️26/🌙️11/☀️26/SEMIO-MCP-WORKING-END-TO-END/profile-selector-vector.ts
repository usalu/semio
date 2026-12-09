import {renderCargoProfileConfigurationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
const rows=[
 ["prototype","Cargo.toml","repository"],["release","Cargo.toml","repository"],
 ["prototype","🌎️hub/Cargo.toml","repository"],["release","🌎️hub/Cargo.toml","repository"],
 ["prototype","🧰️framework/Cargo.toml","repository"],["release","✏️s/🗄️x","isolated"],
 ["prototype","🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml","isolated"],
] as const;
const out=rows.map(([mode,owner,kind])=>({mode,owner,kind,selectors:renderCargoProfileConfigurationV1({version:1,mode,target:"x86_64-unknown-linux-gnu",producer:"artifact",operation:"test"},owner,kind).selectors}));
console.log(JSON.stringify(out,null,1));
