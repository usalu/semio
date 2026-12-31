/** 💽️ Refuses writes to exactly one test-page database while preserving all reads. */
export function installRasterWriteRefusal(databaseName: string): void {
  const prototype = IDBDatabase.prototype;
  const original = prototype.transaction;
  const dataset = document.documentElement.dataset;
  dataset.rasterDeniedWrites = "0";
  prototype.transaction = function (this: IDBDatabase, ...args: Parameters<IDBDatabase["transaction"]>): IDBTransaction {
    if (this.name === databaseName && args[1] === "readwrite") {
      dataset.rasterDeniedWrites = String(Number(dataset.rasterDeniedWrites) + 1);
      throw new DOMException("Raster fixture exhausted the document store quota", "QuotaExceededError");
    }
    return Reflect.apply(original, this, args);
  };
  Reflect.set(window, "__rasterRestoreDocumentWrites", () => {
    prototype.transaction = original;
    Reflect.deleteProperty(window, "__rasterRestoreDocumentWrites");
  });
}
