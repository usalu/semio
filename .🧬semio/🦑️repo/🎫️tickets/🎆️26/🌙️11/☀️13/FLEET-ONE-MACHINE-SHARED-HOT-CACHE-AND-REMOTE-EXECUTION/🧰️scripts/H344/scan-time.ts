const root = process.cwd();
const { generatedPrerequisiteArgumentsV1 } = await import(`${root}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts`);
const { generatedScanPortsV1 } = await import(`${root}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📡️scan-feed/🟦️.ts`);
const rows: number[] = [];
for (let i = 0; i < 2; i++) { const t = performance.now(); const r = await generatedPrerequisiteArgumentsV1(root, { ...generatedScanPortsV1(root) }); rows.push(Math.round(performance.now() - t)); console.log(JSON.stringify({ run: i, ms: rows[i], requests: r.length })); }
