/** 🎨️ Writes the generated styling artifacts from 🔣️.json without the repo door, for when the Cargo workspace is incomplete. */
const S = `${process.cwd()}/🧰️framework/🔨️modules`;
const { generateStylingArtifacts } = await import(`${S}/🖱️ui/🎨️styling/📽️projection/🟦️.ts`);
const { writeGeneratedFileIfChanged } = await import(`${S}/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🗂️files/🟦️.ts`);
generateStylingArtifacts(writeGeneratedFileIfChanged);
export {};
