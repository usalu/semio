/** 📥 Waits for the exact download or a relevant export failure from the active page. */
export async function awaitLayoutDownload(page, action, invoke, timeoutMs = 120000) {
  let onDownload, onConsole, onPageError, timer;
  const result = new Promise((resolve, reject) => {
    onDownload = resolve;
    onConsole = message => {
      if (message.type() !== "error") return;
      const text = message.text();
      if (/\blayout[.-]export[.-]|\bpublishing download failed\b|\bundeclared refusal app\.message: layout\./i.test(text)) {
        reject(new Error(action + " failed: " + text));
      }
    };
    onPageError = error => reject(new Error(action + " failed: " + error.message, { cause: error }));
    page.on("download", onDownload);
    page.on("console", onConsole);
    page.on("pageerror", onPageError);
    timer = setTimeout(() => reject(new Error(action + " did not start a download within " + timeoutMs + " ms")), timeoutMs);
  });
  try {
    const [download] = await Promise.all([result, Promise.resolve().then(invoke)]);
    return download;
  } finally {
    clearTimeout(timer);
    page.off("download", onDownload);
    page.off("console", onConsole);
    page.off("pageerror", onPageError);
  }
}
