import { PRELOAD_FALLBACK_EVENT, RECOVERY_REVISION_ATTRIBUTE, REQUIRED_PRELOAD_FAILED_EVENT, SPECULATION_FAILED_EVENT } from "../../🎯️targets/⚛️react/🔨️modules/⚡️intent-preload/🟦️.ts";

/** 🔑️ Session storage key holding the last recovery navigation and its original pathname. */
export const STALE_CHUNK_RELOAD_KEY = "staffage.stale-chunk-reload";

/** 🎬️ The hashed entry script in the generated release document. */
export const STALE_CHUNK_ENTRY_ID = "staffage-entry";

/** 🟢️ The archive entry dispatches this after it mounts successfully. */
export const STALE_CHUNK_MOUNTED_EVENT = "staffage:archiveMounted";

/** 🧭️ Reserved path prefix for fresh copies of the release document served through the static 404 alias. */
export const STALE_CHUNK_RECOVERY_PATH_PREFIX = "/__staffage_recovery-";

const STARTUP_RETRY_ID = "staffage-startup-retry";

/** 🧯️ Provides a retry screen independently of the archive entry module and stylesheet. */
export const STAFFAGE_STARTUP_RETRY_MARKUP = `<template id="${STARTUP_RETRY_ID}">
      <main style="box-sizing:border-box;max-width:38rem;margin:auto;padding:2rem 1rem;font:1rem system-ui,sans-serif">
        <section lang="en">
          <h1>Staffage could not start</h1>
          <p id="staffage-startup-en">Check your connection, then try loading the archive again.</p>
          <button type="button" aria-describedby="staffage-startup-en" data-staffage-retrying="Trying again…" style="font:inherit;min-height:44px;padding:.5rem 1rem">Try again</button>
        </section>
        <section lang="de">
          <h1>Staffage konnte nicht gestartet werden</h1>
          <p id="staffage-startup-de">Prüfe deine Verbindung und lade das Archiv erneut.</p>
          <button type="button" aria-describedby="staffage-startup-de" data-staffage-retrying="Erneuter Versuch…" style="font:inherit;min-height:44px;padding:.5rem 1rem">Erneut versuchen</button>
        </section>
      </main>
    </template>`;

/** 🛟️ Inline release script that runs before the hashed entry. The static host serves the archive document for the unique recovery pathname, with a fresh cache key. Keep the query and fragment intact and restore the original pathname after mounting.
 * @see https://vite.dev/guide/build#load-error-handling */
export const STALE_CHUNK_BOOT_SCRIPT = `(() => {
  const key = "${STALE_CHUNK_RELOAD_KEY}";
  const prefix = "${STALE_CHUNK_RECOVERY_PATH_PREFIX}";
  const initialPath = new URL(window.location.href).pathname;
  if (initialPath.startsWith(prefix)) window.document.documentElement.setAttribute("${RECOVERY_REVISION_ATTRIBUTE}", initialPath.slice(prefix.length));
  function read(storage) {
    const raw = storage.getItem(key);
    try {
      const state = JSON.parse(raw ?? "null");
      if (Number.isFinite(state?.started) && typeof state.recoveryPath === "string" && state.recoveryPath.startsWith(prefix) && typeof state.returnPath === "string" && state.returnPath.startsWith("/") && !state.returnPath.startsWith(prefix)) return state;
    } catch {}
    return null;
  }
  function recover(manual = false) {
    try {
      const storage = window.sessionStorage;
      const last = read(storage);
      const started = Date.now();
      if (!manual && last !== null && started - last.started < 60000) return false;
      const url = new URL(window.location.href);
      const alreadyRecovering = url.pathname.startsWith(prefix);
      if (alreadyRecovering && last?.recoveryPath !== url.pathname) return false;
      const returnPath = alreadyRecovering ? last.returnPath : url.pathname;
      const recoveryPath = prefix + started + "-" + window.crypto.randomUUID();
      url.pathname = recoveryPath;
      storage.setItem(key, JSON.stringify({ started, recoveryPath, returnPath }));
      window.location.replace(url.href);
      return true;
    } catch { return false; }
  }
  function offerStartupRetry() {
    const root = window.document.getElementById("root");
    const template = window.document.getElementById("${STARTUP_RETRY_ID}");
    if (!root || !template) return;
    const content = template.content.cloneNode(true);
    const preferred = (window.navigator.languages || []).map(language => language.split("-")[0]).find(language => language === "en" || language === "de");
    if (preferred) for (const section of content.querySelectorAll("section[lang]")) {
      if (section.lang !== preferred) section.remove();
    }
    const buttons = content.querySelectorAll("button");
    for (const button of buttons) button.addEventListener("click", () => {
      for (const button of buttons) button.disabled = true;
      button.textContent = button.dataset.staffageRetrying;
      if (!recover(true)) window.location.reload();
    });
    window.document.documentElement.dataset.semioStyled = "ready";
    root.replaceChildren(content);
    buttons[0]?.focus();
  }
  window.addEventListener("error", (event) => {
    const script = event.target;
    if (script?.id !== "${STALE_CHUNK_ENTRY_ID}" || script.tagName !== "SCRIPT" || script.type !== "module") return;
    if (recover()) event.preventDefault();
    else if (window.document.getElementById("${STARTUP_RETRY_ID}")) offerStartupRetry();
    else window.addEventListener("DOMContentLoaded", offerStartupRetry, { once: true });
  }, true);
  const failures = new WeakMap();
  const isFailure = (value) => typeof value === "object" && value !== null;
  function failure(error) {
    let state = failures.get(error);
    if (!state) {
      state = { pending: new Set(), speculative: false, handled: false, required: false, armed: false };
      failures.set(error, state);
    }
    return state;
  }
  function decide(state) {
    if (!state.armed) return;
    if ((state.required || (!state.speculative && !state.handled && state.pending.size === 0)) && recover()) {
      state.armed = false;
      state.event.preventDefault();
    }
  }
  window.addEventListener("${SPECULATION_FAILED_EVENT}", (event) => {
    if (isFailure(event.detail)) failure(event.detail).speculative = true;
  });
  window.addEventListener("${REQUIRED_PRELOAD_FAILED_EVENT}", (event) => {
    if (!isFailure(event.detail)) return;
    const state = failure(event.detail);
    state.required = true;
    decide(state);
  });
  window.addEventListener("${PRELOAD_FALLBACK_EVENT}", (event) => {
    const { error, token, outcome } = event.detail || {};
    if (!isFailure(error) || !isFailure(token)) return;
    const state = failure(error);
    if (outcome === "pending") {
      state.pending.add(token);
      return;
    }
    if (!state.pending.delete(token)) return;
    if (outcome === "failed") state.required = true;
    else state.handled = true;
    decide(state);
  });
  window.addEventListener("vite:preloadError", (event) => {
    const error = event.payload;
    if (!isFailure(error)) {
      if (recover()) event.preventDefault();
      return;
    }
    const state = failure(error);
    if (state.event) return;
    state.event = event;
    setTimeout(() => { state.armed = true; decide(state); }, 0);
  });
  window.addEventListener("${STALE_CHUNK_MOUNTED_EVENT}", () => {
    try {
      const url = new URL(window.location.href);
      if (!url.pathname.startsWith(prefix)) return;
      const last = read(window.sessionStorage);
      if (last?.recoveryPath !== url.pathname) return;
      url.pathname = last.returnPath;
      window.history.replaceState(window.history.state, "", url.href);
    } catch {}
  }, { once: true });
})();`;
