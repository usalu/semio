const test="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/🔗️mounted-parent/🟦️.test.ts";
const child=Bun.spawn([process.execPath,"test",test],{stdout:"inherit",stderr:"inherit",stdin:"inherit"});
process.exit(await child.exited);
