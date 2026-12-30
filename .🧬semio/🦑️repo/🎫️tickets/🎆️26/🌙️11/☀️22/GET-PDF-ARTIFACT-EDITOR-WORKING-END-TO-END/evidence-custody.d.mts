/** 📦️ Saves optional record evidence while retaining any write failure across context closure. */
export function closeWithEvidence<T>(read: () => Promise<T>, write: (records: T) => Promise<void>, close: () => Promise<unknown>): Promise<void>;
