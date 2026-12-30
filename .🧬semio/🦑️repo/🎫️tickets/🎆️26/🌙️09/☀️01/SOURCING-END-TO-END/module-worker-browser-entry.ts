import { requirePluginStoreControllerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";
Object.assign(globalThis, {
  exerciseWorker: (url: string) => requirePluginStoreControllerV1(navigator.serviceWorker, url, 5000).then(result => result.registration.active === navigator.serviceWorker.controller),
});
