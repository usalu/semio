/** 🥇️ Draft of the keep-your-place law of the compiler broker: apply.py puts these two functions into the admission module (`admissionOrderV1` gets the aged-first rule, `retryBudgetStartV1` is the TS twin of the Rust `retry_budget_start`). */
export type AgedWaiterV1=Readonly<{remainingMs:number;predictedBytes:number;arrival:number;firstAskedMs?:number}>;

/** 🥇️ Waiter priority: a unit that already waited `agedAfterMilliseconds` since its first ask (it was refused once and asks again) goes first, oldest first ask first; every other waiter keeps the longest recorded remaining path, the largest predicted peak, then arrival order. */
export function admissionOrderKeepingPlaceV1<T extends AgedWaiterV1>(waiters:readonly T[],nowMs:number,agedAfterMilliseconds:number):T[]{
 const aged=(waiter:T):boolean=>waiter.firstAskedMs!==undefined&&nowMs-waiter.firstAskedMs>=agedAfterMilliseconds;
 return [...waiters].sort((left,right)=>aged(left)!==aged(right)?(aged(left)?-1:1):aged(left)?left.firstAskedMs!-right.firstAskedMs!||left.arrival-right.arrival:right.remainingMs-left.remainingMs||right.predictedBytes-left.predictedBytes||left.arrival-right.arrival);
}

/** ⏳️ The instant the retry budget of `repo cargo` counts from: a round that started more units than the round before (and more than the one unit that was refused) made progress and starts the budget anew, any other round keeps the start of the first run. */
export function retryBudgetStartV1(input:Readonly<{beganMs:number;nowMs:number;startedBefore:number;started:number}>):number{
 return input.started>input.startedBefore&&input.started>1?input.nowMs:input.beganMs;
}
