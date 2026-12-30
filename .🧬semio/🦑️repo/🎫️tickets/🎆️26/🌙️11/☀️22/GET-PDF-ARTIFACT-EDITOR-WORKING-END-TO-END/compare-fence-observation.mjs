/** 🧭️ Distinguishes observed failures from missing Compare ownership evidence. */
export function assessCompareObservation(kind, value) {
  if (value.staleReportSeen) return {pass:false,category:"failure",reason:"stale-report-visible"};
  if (!value.operationTask) return {pass:false,category:"precondition",reason:"compare-operation-task-not-observed"};
  if (kind==="cancel") {
    if (!value.cancelControl) return {pass:false,category:"precondition",reason:"compare-cancel-control-not-observed"};
    if (!value.cancelClicked || !value.cancellingSeen) return {pass:false,category:"failure",reason:"cancel-action-not-observed"};
    if (!value.taskRetired) return {pass:false,category:"failure",reason:"compare-task-did-not-retire"};
    if (!value.previousDocumentSaved) return {pass:false,category:"failure",reason:"prior-document-not-editable"};
    if (!value.terminal || value.terminal.bound!==true) return {pass:false,category:"precondition",reason:"typed-terminal-not-observable"};
    return value.terminal.kind==="cancelled"
      ? {pass:true,category:"pass",reason:"cancelled-without-stale-report"}
      : {pass:false,category:"failure",reason:"terminal-not-cancelled"};
  }
  if (kind==="supersede" || kind==="document") {
    if (!value.replacementAccepted) return {pass:false,category:"precondition",reason:"replacement-not-admitted"};
    if (!value.oldActiveAtReplacement) return {pass:false,category:"precondition",reason:"old-work-not-active-at-replacement"};
    if (!value.taskRetired) return {pass:false,category:"failure",reason:"old-task-did-not-retire"};
    if (!value.currentDocumentSaved) return {pass:false,category:"failure",reason:"current-document-not-editable"};
    if (!value.terminal || value.terminal.bound!==true || value.terminal.afterReplacement!==true)
      return {pass:false,category:"precondition",reason:"late-typed-terminal-not-observable"};
    if (!["cancelled","completed"].includes(value.terminal.kind)) return {pass:false,category:"failure",reason:"unexpected-terminal"};
    if (value.terminal.kind==="completed" && value.effectAttemptObserved!==true)
      return {pass:false,category:"precondition",reason:"late-effect-attempt-not-observable"};
    return {pass:true,category:"pass",reason:"superseded-work-did-not-publish"};
  }
  return {pass:false,category:"failure",reason:"unknown-scenario"};
}
