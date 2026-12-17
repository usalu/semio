const m = await import("C:/semio/🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧵️spawned-job-drive/🟦️.ts");
for (const [name, fn] of Object.entries(m)) if (typeof fn === "function") { await (fn as () => unknown)(); console.log("ran", name); }
