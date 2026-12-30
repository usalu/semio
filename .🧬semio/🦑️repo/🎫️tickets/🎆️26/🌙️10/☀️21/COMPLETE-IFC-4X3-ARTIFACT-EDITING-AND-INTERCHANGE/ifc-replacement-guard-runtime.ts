const replaceModel = document.createElement("dialog");
replaceModel.id = "replace-model";
replaceModel.setAttribute("role", "alertdialog");
replaceModel.setAttribute("aria-labelledby", "replace-model-title");
replaceModel.setAttribute("aria-describedby", "replace-model-message");
const replaceTitle = document.createElement("h2");
replaceTitle.id = "replace-model-title";
const replaceMessage = document.createElement("p");
replaceMessage.id = "replace-model-message";
const replaceKeep = document.createElement("button");
replaceKeep.type = "button";
replaceKeep.id = "replace-model-keep";
replaceKeep.autofocus = true;
const replaceConfirm = document.createElement("button");
replaceConfirm.type = "button";
replaceConfirm.id = "replace-model-confirm";
replaceModel.append(replaceTitle, replaceMessage, replaceKeep, replaceConfirm);
document.body.append(replaceModel);
let pendingReplacement: { current: Model; edit: object; read: (control: OperationControl) => Promise<OpenInput | undefined>; origin: HTMLElement } | undefined;
function keepReplacement(): void {
 const pending = pendingReplacement;
 pendingReplacement = undefined;
 if (replaceModel.open) replaceModel.close();
 const origin = pending?.origin;
 if (origin?.isConnected && !("disabled" in origin && origin.disabled)) origin.focus();
 else canvas.focus();
}
replaceKeep.onclick = keepReplacement;
replaceModel.addEventListener("cancel", event => { event.preventDefault(); keepReplacement(); });
replaceModel.addEventListener("close", () => { if (!replaceModel.open && pendingReplacement) keepReplacement(); });
replaceConfirm.onclick = () => {
 const pending = pendingReplacement;
 pendingReplacement = undefined;
 replaceModel.close("replace");
 if (pending && model === pending.current && editIdentity === pending.edit && !draftChooser.open) void openSource(pending.read);
};
function requestReplacement(read: (control: OperationControl) => Promise<OpenInput | undefined>, origin: HTMLElement): void {
 if (!locale || draftChooser.open || replaceModel.open || (operation && operation.kind !== "opening")) return;
 if (operation?.kind === "opening") operation.controller.abort();
 if (!model || !acceptedEdits) { void openSource(read); return; }
 pendingReplacement = { current: model, edit: editIdentity, read, origin };
 replaceModel.returnValue = "";
 replaceModel.showModal();
 replaceKeep.focus();
}
