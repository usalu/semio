Bun.plugin({
  name: "rebaseline-test-baseline",
  setup(builder) {
    builder.onLoad({ filter: /🔁️replica[\\/]🟦️\.ts$/u }, async ({ path }) => {
      const current = await Bun.file(path).text();
      const start = current.indexOf("  const rebaselineCandidates=new Map");
      const end = current.indexOf("  prepared.forEach", start);
      const witness = ',rebaselinePublished?.has(entry.path)===true';
      if (start < 0 || end < 0 || !current.includes(witness)) throw Error("Exact rebaseline overlay inputs required");
      const baseline = (current.slice(0, start) + current.slice(end)).replace(witness, "");
      console.log("Testing pre-change publication witness on isolated module load");
      return { contents: baseline, loader: "ts" };
    });
  },
});
