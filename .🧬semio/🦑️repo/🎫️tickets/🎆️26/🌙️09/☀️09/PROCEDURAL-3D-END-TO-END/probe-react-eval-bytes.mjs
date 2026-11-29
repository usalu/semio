/** 📏️ Measures projected evaluation and status sizes in the active React journey. */
const [port, origin] = process.argv.slice(2);
const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const page = pages.find(({ type, url }) => type === "page" && url.startsWith(`${origin}/`));
if (!page) throw Error(`No journey page at ${origin}`);

const socket = new WebSocket(page.webSocketDebuggerUrl);
try {
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve, { once: true });
    socket.addEventListener("error", reject, { once: true });
  });
  const projectionLengths = () => [...document.querySelectorAll("[data-status-json]")].map((element) => {
    const status = element.getAttribute("data-status-json");
    const encoder = new TextEncoder();
    const key = Object.keys(element).find((name) => name.startsWith("__reactFiber$"));
    for (let fiber = element[key]; fiber; fiber = fiber.return) {
      const scene = fiber.memoizedProps?.node?.nodeGraph;
      if (typeof scene?.evalJson === "string") {
        return { id: element.closest("[data-surface-id]")?.dataset.surfaceId, statusBytes: encoder.encode(status).length, evalBytes: encoder.encode(scene.evalJson).length };
      }
    }
    return { id: element.closest("[data-surface-id]")?.dataset.surfaceId, statusBytes: encoder.encode(status).length };
  });
  const reply = new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(Error("DevTools projection measurement timed out")), 15_000);
    socket.addEventListener("message", (event) => {
      const message = JSON.parse(event.data);
      if (message.id !== 1) return;
      clearTimeout(timer);
      if (message.error || message.result?.exceptionDetails) reject(Error(JSON.stringify(message)));
      else resolve(message.result.result.value);
    });
  });
  const expression = `({ projections: (${projectionLengths.toString()})(), crossings: globalThis.__semioCrossingCensus })`;
  socket.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params: { expression, returnByValue: true } }));
  console.log(JSON.stringify(await reply));
} finally {
  socket.close();
}
