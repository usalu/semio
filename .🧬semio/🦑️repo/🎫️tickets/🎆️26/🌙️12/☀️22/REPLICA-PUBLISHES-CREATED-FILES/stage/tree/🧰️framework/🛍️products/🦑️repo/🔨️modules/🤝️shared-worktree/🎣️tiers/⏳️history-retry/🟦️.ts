/** ⏳️ When a put that waits for the committed history asks git again, and when its wait is reported (twin of `🦀️.rs`).
 * @see ./🧬️schema/🔣️.json `HistoryRetryPolicy` */
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const HISTORY_RETRY_POLICY_V1=schema.definitions.HistoryRetryPolicy.const;

/** ⏳️ The failed questions about one path (schema `HistoryRetry`). */
export type HistoryRetryV1=Readonly<{attempts:number;sinceMs:number;nextMs:number}>;

/** ⏰️ Whether git is asked about a path at `now`: nothing failed yet, the pause is over, or the clock was set back by more than the longest pause. */
export const historyDueV1=(row:HistoryRetryV1|undefined,now:number):boolean=>row===undefined||now>=row.nextMs||row.nextMs-now>HISTORY_RETRY_POLICY_V1.maximumMilliseconds;

/** 📈️ What is remembered after a question at `now` that git did not decide. */
export function historyFailedV1(row:HistoryRetryV1|undefined,now:number):HistoryRetryV1{
 const {firstMilliseconds,factor,maximumMilliseconds}=HISTORY_RETRY_POLICY_V1,attempts=(row?.attempts??0)+1;
 return {attempts,sinceMs:row?.sinceMs??now,nextMs:now+Math.min(maximumMilliseconds,firstMilliseconds*factor**(attempts-1))};
}

/** 📣️ Whether the wait of a path belongs to the `history-unreadable` finding. */
export const historyReportedV1=(row:HistoryRetryV1):boolean=>row.attempts>=HISTORY_RETRY_POLICY_V1.reportAttempts;
