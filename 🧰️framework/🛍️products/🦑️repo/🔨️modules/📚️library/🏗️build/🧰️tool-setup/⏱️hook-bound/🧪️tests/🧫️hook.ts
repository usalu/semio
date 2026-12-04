console.log("[tool-hook-phase] tectonic verify material");
console.log("[tool-hook-phase] tectonic verify material secret");
console.log("[tool-hook-parent] tectonic verify channel-open");
console.error("secret stderr");
if(process.argv.includes("failure"))process.exitCode=7;
