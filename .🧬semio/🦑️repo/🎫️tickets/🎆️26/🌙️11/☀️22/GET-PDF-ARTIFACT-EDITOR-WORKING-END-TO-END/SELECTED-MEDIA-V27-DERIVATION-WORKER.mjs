// 🧪 Runs each owner oracle in an isolated module environment.
self.onmessage = async ({ data }) => {
  try { self.postMessage({ files: (await import(new URL(data, import.meta.url))).regeneratedFiles }); }
  catch (error) { self.postMessage({ error: String(error?.stack ?? error) }); }
};
