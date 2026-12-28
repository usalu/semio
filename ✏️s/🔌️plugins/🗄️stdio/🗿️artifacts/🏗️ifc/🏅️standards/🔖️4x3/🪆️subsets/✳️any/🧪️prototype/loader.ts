/** 🚀 Load the matching editor edition only after the user chooses a language. */
declare const IFC_APP_VERSION: string;

const language = document.getElementById("language") as HTMLSelectElement;
const status = document.getElementById("loader-status")!;
const retry = document.getElementById("loader-retry") as HTMLButtonElement;
const labels = {
  en: { loading: "Loading IFC editor", failed: "The IFC editor could not load", retry: "Try again" },
  de: { loading: "IFC-Editor wird geladen", failed: "Der IFC-Editor konnte nicht geladen werden", retry: "Erneut versuchen" },
};
let pending = false;
let attempts = 0;

function selectedLabels() {
  const selected = language.value;
  if (selected !== "en" && selected !== "de") return;
  document.documentElement.lang = selected;
  return labels[selected];
}

async function start(): Promise<void> {
  const text = selectedLabels();
  if (!text) return;
  status.textContent = text.loading;
  retry.hidden = true;
  if (pending) return;
  pending = true;
  try {
    const url = new URL("./app.js", import.meta.url);
    url.searchParams.set("v", IFC_APP_VERSION);
    if (attempts) url.searchParams.set("retry", String(attempts));
    const editor = await import(url.href) as { activateIfcEditor: () => void };
    editor.activateIfcEditor();
    status.textContent = "";
    language.removeEventListener("change", start);
    retry.removeEventListener("click", start);
  } catch {
    const failed = selectedLabels();
    if (failed) {
      status.textContent = failed.failed;
      retry.textContent = failed.retry;
      retry.hidden = false;
    }
    attempts++;
  } finally { pending = false; }
}

language.addEventListener("change", start);
retry.addEventListener("click", start);
if (language.value) void start();
