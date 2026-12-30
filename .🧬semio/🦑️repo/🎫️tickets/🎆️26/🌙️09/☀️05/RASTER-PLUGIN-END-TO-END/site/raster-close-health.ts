import assert from "node:assert/strict";

/** 🚪️ Refuses a release scenario if its document-close action or subsequent actor health failed. */
export function assertRasterCloseHealthV1(result:Readonly<{menu:string;stopped:boolean;log:readonly string[];errors:readonly string[]}>):void{
  assert.equal(result.menu,"ok","File > New must be admitted during document-close verification");
  assert.equal(result.stopped,false,"The plugin stopped while closing the document");
  assert.deepEqual(result.log.filter(line=>line!=="uncaught ResizeObserver loop completed with undelivered notifications."),[],"The actor reported a fault while closing the document");
  assert.deepEqual(result.errors,[],"The page reported an error while closing the document");
}
