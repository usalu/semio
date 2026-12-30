new Worker(new URL("./worker-a.js", import.meta.url), { type: "module" });
new Worker(new URL("./worker-b.js", import.meta.url), { type: "module" });
