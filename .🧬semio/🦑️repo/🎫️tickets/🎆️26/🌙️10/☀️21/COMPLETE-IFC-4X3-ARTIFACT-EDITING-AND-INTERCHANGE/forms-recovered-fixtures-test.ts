const base = process.cwd() + "/✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any";
const command = await import(base + "/✏️editor/🎮️commands/🎯️set-try-value/🧪️tests/🟦️.ts");
const windowTest = await import(base + "/✏️editor/🎭️modes/📝️blueprint/🪟️windows/▶️try/🎚️config/🧪️tests/🔬️window/🟦️.ts");
command.testFormsTryValueTarget();
windowTest.testFormsTryWindowOwnership();
console.log("Both Forms fixture consumers passed");
