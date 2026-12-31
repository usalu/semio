/** 🔔 Announces a verified editor update that is waiting for its initial activation. */
import assert from "node:assert/strict";

const replace=(body:string,before:string,after:string)=>{
  assert.equal(body.split(before).length,2,before);
  return body.replace(before,()=>after);
};

export function announceOfflineUpdateInLoader(source:string){
  const element=replace(source,'const status = document.getElementById("loader-status")!;',
    'const status = document.getElementById("loader-status")!;\nconst updateStatus = document.getElementById("offline-update-status")!;');
  const translations=replace(replace(element,'retry: "Try again" }','retry: "Try again", update: "Update ready. Close all IFC editor tabs, then open the editor again." }'),
    'retry: "Erneut versuchen" }','retry: "Erneut versuchen", update: "Update bereit. Alle IFC-Editor-Tabs schließen und den Editor erneut öffnen." }');
  const ready=replace(translations,"async function start(): Promise<void> {",`function trackOfflineUpdate(registration:ServiceWorkerRegistration):void {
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

async function start(): Promise<void> {`);
  return replace(ready,'navigator.serviceWorker.register(worker,{updateViaCache:"none"}).catch(()=>{})',
    'navigator.serviceWorker.register(worker,{updateViaCache:"none"}).then(trackOfflineUpdate).catch(()=>{})');
}

export function announceOfflineUpdateInMarkup(source:string){
  return replace(source,'        <button id="loader-retry" type="button" hidden></button>',
    '        <button id="loader-retry" type="button" hidden></button>\n        <span id="offline-update-status" role="status" hidden></span>');
}
