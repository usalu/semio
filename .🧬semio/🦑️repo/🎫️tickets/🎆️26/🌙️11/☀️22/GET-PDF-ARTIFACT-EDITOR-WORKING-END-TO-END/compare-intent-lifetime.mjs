const same = (left, right) => left.instance === right.instance && left.document === right.document && left.revision === right.revision;
const pending = (state, event, stage) => state.pending?.id === event.id && state.pending.stage === stage;
const visible = state => state.report !== null && same(state.report.source, state.source);

/** 🪪️ A local Compare view starts on one committed source. */
export function begin(source) {
    return { source, pending: null, report: null, active: null };
}

/** 🪜️ Applies one Compare intent transition to its captured local owner. */
export function apply(state, event) {
    if (event.kind === "revision" && event.source.instance === state.source.instance) {
        if (same(state.source, event.source)) return { state, accepted: true };
        return { state: { ...state, source: event.source, pending: null, active: null }, accepted: true };
    }
    if (!same(event.source, state.source)) return { state, accepted: false };
    switch (event.kind) {
        case "start":
            if (event.id !== null) return { state: { ...state, pending: { id: event.id, stage: "picker" } }, accepted: true };
            break;
        case "picked":
            if (pending(state, event, "picker")) return { state: { ...state, pending: { id: event.id, stage: "decode" } }, accepted: true };
            break;
        case "finish":
            if (pending(state, event, "decode")) return { state: { ...state, pending: null, report: { id: event.id, source: event.source }, active: null }, accepted: true };
            break;
        case "cancel":
            if (state.pending?.id === event.id) return { state: { ...state, pending: null }, accepted: true };
            break;
        case "clear":
            return { state: { ...state, pending: null, report: null, active: null }, accepted: true };
        case "row":
            if (visible(state) && state.report.id === event.id && Number.isInteger(event.row) && event.row >= 0 && event.row < 100) {
                return { state: { ...state, active: event.row }, accepted: true };
            }
            break;
    }
    return { state, accepted: false };
}

/** 🪟 Reports the pending and displayed results after an intent event. */
export function observe({ state, accepted }) {
    return [accepted, state.pending?.id ?? null, state.report?.id ?? null, visible(state) ? "current" : state.report === null ? "empty" : "stale", state.active];
}
