/** 🕰️ Observes static startup independently of the extension work triggered by first mount. */
import assert from "node:assert/strict";

const isPart = path => path.includes("/semio-parts/");

export function startupRequestPaths(manifest, documentUrl) {
  const origin = new URL(documentUrl).origin;
  const path = value => {
    const resource = new URL(value, documentUrl);
    assert.equal(resource.origin, origin, "Startup manifest resources must use the candidate origin");
    return resource.pathname;
  };
  const startup = new Set(manifest.files.filter(file => file.load !== "on-demand").flatMap(file => file.parts.map(part => path(part.path))));
  const optional = new Set(manifest.files.filter(file => file.load === "on-demand").flatMap(file => file.parts.map(part => path(part.path))).filter(part => !startup.has(part)));
  return { startup, optional, entries: new Set(manifest.entries.map(path)) };
}

export function assertPausedBeforeParts(requests) {
  assert.deepEqual(requests.filter(row => isPart(row.path)).map(row => row.path), [], "The first attempt must pause before any core request");
}

export function assertStartupRequestOrder(paths, requests, boundaries, warm = false) {
  const { timeOrigin, renderer, scene } = boundaries;
  assert.ok(Number.isFinite(renderer) && renderer >= timeOrigin && renderer <= scene, "Missing renderer activation before first scene");
  const elapsed = at => Math.round(at - timeOrigin);
  const throughScene = requests.filter(row => row.at >= timeOrigin && row.at <= scene).sort((a, b) => a.at - b.at);
  const entry = throughScene.find(row => paths.entries.has(row.path));
  assert.ok(entry, "Missing declared renderer entry request before first scene");
  assert.ok(paths.startup.size, "The release manifest must declare startup parts");
  const parts = throughScene.filter(row => isPart(row.path));
  const unknown = parts.filter(row => !paths.startup.has(row.path) && !paths.optional.has(row.path));
  assert.deepEqual(unknown.map(row => row.path), [], "Startup requested parts outside the pinned release manifest");
  const startup = parts.filter(row => paths.startup.has(row.path));
  if (warm) {
    assert.deepEqual(startup.map(row => row.path), [], "Warm startup fetched cached Wasm parts");
  } else {
    assert.deepEqual(startup.map(row => row.path).sort(), [...paths.startup].sort(), "Cold startup must fetch each startup Wasm part exactly once");
    assert.ok(startup.every(row => row.at <= renderer), "Cold startup must request each startup part before renderer activation");
  }
  const lazy = parts.filter(row => paths.optional.has(row.path));
  const premature = lazy.filter(row => row.at < Math.max(renderer, entry.at));
  assert.deepEqual(premature.map(row => row.path), [], "On-demand parts were requested before renderer activation or its entry request");
  const extensions = throughScene.filter(row => paths.optional.has(row.path) || decodeURIComponent(row.path).includes("/🧩️extension-modules/"));
  return {
    rendererEntryRequestMs: elapsed(entry.at),
    rendererActivationMs: elapsed(renderer),
    startupPartPaths: startup.map(row => row.path),
    firstExtensionRequestMs: extensions.length ? elapsed(extensions[0].at) : null,
    extensionRequestsThroughScene: extensions.length,
    extensionRequestsFinishedThroughScene: extensions.filter(row => row.finishedAt !== null && row.finishedAt <= scene).length,
    onDemandPartRequestsThroughScene: lazy.length,
  };
}

export async function observeCadStartup(page, url) {
  const origin = new URL(url).origin;
  let observed = new Map();
  page.context().on("request", request => {
    const target = new URL(request.url());
    if (target.origin === origin) observed.set(request, { path: target.pathname, at: Date.now() });
  });
  await page.addInitScript(() => {
    performance.setResourceTimingBufferSize(5000);
    const measurements = { timeOrigin: performance.timeOrigin, renderer: null, scene: null, longTasks: [] };
    window.cadStartupMeasurements = measurements;
    const removeAttribute = Element.prototype.removeAttribute;
    Element.prototype.removeAttribute = function(name) {
      const startsRenderer = name === "value" && this.localName === "progress"
        && this.parentElement?.id === "semio-loader" && this.hasAttribute("value");
      const result = removeAttribute.call(this, name);
      if (startsRenderer && measurements.renderer === null) measurements.renderer = performance.timeOrigin + performance.now();
      return result;
    };
    if (PerformanceObserver.supportedEntryTypes.includes("longtask")) {
      new PerformanceObserver(list => {
        for (const entry of list.getEntries()) measurements.longTasks.push([entry.startTime, entry.duration]);
      }).observe({ type: "longtask", buffered: true });
    }
    const sceneObserver = new MutationObserver(() => {
      const node = document.querySelector("#cad-play-shape [data-instances-json]");
      if (!node || !JSON.parse(node.getAttribute("data-instances-json") ?? "[]").length) return;
      measurements.scene = performance.timeOrigin + performance.now();
      sceneObserver.disconnect();
    });
    sceneObserver.observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-instances-json"] });
  });
  return {
    reset: () => { observed = new Map(); },
    requests: () => [...observed].map(([request, row]) => {
      const { startTime, responseEnd } = request.timing();
      const at = startTime > 0 ? startTime : row.at;
      return { path: row.path, at, finishedAt: responseEnd >= 0 ? at + responseEnd : null };
    }),
  };
}
