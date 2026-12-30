/** 🚀 Load the editor with the language explicitly chosen for this browser. */
declare const IFC_APP_VERSION: string;

const language = document.getElementById("language") as HTMLSelectElement;
const status = document.getElementById("loader-status")!;
const updateStatus = document.getElementById("offline-update-status")!;
const retry = document.getElementById("loader-retry") as HTMLButtonElement;
const labels = {
  en: { loading: "Loading IFC editor", waiting: "Waiting for a network connection", failed: "The IFC editor could not load", retry: "Try again", update: "Update ready. Close all IFC editor tabs, then open the editor again." },
  de: { loading: "IFC-Editor wird geladen", waiting: "Wartet auf eine Netzwerkverbindung", failed: "Der IFC-Editor konnte nicht geladen werden", retry: "Erneut versuchen", update: "Update bereit. Alle IFC-Editor-Tabs schließen und den Editor erneut öffnen." },
};
const languagePreference = "ifc.editor.language";
let pending = false;
let attempts = 0;
let connections = 0;

function isEditorLanguage(value: string | null): value is "en" | "de" {
  return value === "en" || value === "de";
}

function retainedLanguage(): "en" | "de" | undefined {
  try {
    const saved = sessionStorage.getItem(languagePreference);
    if (isEditorLanguage(saved)) return saved;
  } catch { }
  try {
    const saved = localStorage.getItem(languagePreference);
    if (isEditorLanguage(saved)) return saved;
  } catch { }
}

function rememberTabLanguage(value: "en" | "de"): void {
  try { sessionStorage.setItem(languagePreference, value); }
  catch { }
}

function rememberLanguage(): void {
  const chosen = language.value;
  if (!isEditorLanguage(chosen)) return;
  rememberTabLanguage(chosen);
  try { localStorage.setItem(languagePreference, chosen); }
  catch { }
}

function selectedLabels() {
  const selected = language.value;
  if (!isEditorLanguage(selected)) return;
  document.documentElement.lang = selected;
  return labels[selected];
}

function resumeOnConnection(): void {
  connections++;
  void start();
}

function trackOfflineUpdate(registration:ServiceWorkerRegistration):void {
  const update=()=>{
    const chosen=language.value;
    const message=isEditorLanguage(chosen)&&registration.active&&registration.waiting?.state==="installed"
      ?labels[chosen].update:"";
    updateStatus.hidden=!message;
    updateStatus.textContent=message;
  };
  const observe=()=>{
    registration.installing?.addEventListener("statechange",update);
    update();
  };
  registration.addEventListener("updatefound",observe);
  navigator.serviceWorker.addEventListener("controllerchange",update);
  document.addEventListener("visibilitychange",update);
  language.addEventListener("change",update);
  observe();
}

async function start(): Promise<void> {
  const text = selectedLabels();
  if (!text) return;
  retry.hidden = true;
  if (!pending && attempts > 0 && !navigator.onLine) {
    status.textContent = text.waiting;
    return;
  }
  status.textContent = text.loading;
  if (pending) return;
  const connection = connections;
  let resumedDuringLoad = false;
  pending = true;
  try {
    const url = new URL("./app.js", import.meta.url);
    url.searchParams.set("v", IFC_APP_VERSION);
    if (attempts) url.searchParams.set("retry", String(attempts));
    const editor = await import(url.href) as { activateIfcEditor: () => void };
    editor.activateIfcEditor();
    if(isSecureContext&&"serviceWorker" in navigator){
      const worker=new URL("./offline.js",import.meta.url);
      void navigator.serviceWorker.register(worker,{updateViaCache:"none"}).then(trackOfflineUpdate).catch(()=>{});
    }
    status.textContent = "";
    language.removeEventListener("change", start);
    retry.removeEventListener("click", start);
    window.removeEventListener("online", resumeOnConnection);
  } catch {
    const failed = selectedLabels();
    const online = navigator.onLine;
    if (failed) {
      status.textContent = online ? failed.failed : failed.waiting;
      retry.textContent = failed.retry;
      retry.hidden = !online;
    }
    attempts++;
    resumedDuringLoad = online && connections !== connection;
  } finally { pending = false; }
  if (resumedDuringLoad) void start();
}

const retained = retainedLanguage();
if (isEditorLanguage(language.value)) {
  rememberLanguage();
} else if (retained) {
  language.value = retained;
  rememberTabLanguage(retained);
}
language.addEventListener("change", rememberLanguage);
language.addEventListener("change", start);
retry.addEventListener("click", start);
window.addEventListener("online", resumeOnConnection);
if (language.value) void start();
