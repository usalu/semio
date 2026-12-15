/** 🧮️ Adds the stack traces of one drain to `book` (`{samples,dropped,self:Map,inclusive:Map,attributed:Map}`): the first frame of a trace is its self function, every distinct function of a trace counts once as inclusive, the first function of the script itself (with the one that called it) is charged for the time the engine spent in its natives (file reads, hashing, parsing); a key beyond `maximumKeys` is not added and counted as dropped. */
export function addSampleTracesV1(book: any, traces: any, policy?: Readonly<{
    version: number;
    drainMilliseconds: number;
    bucketsUptimeSeconds: number[];
    top: number;
    maximumKeys: number;
    maximumFrames: number;
}>): any;
/** 🧾️ The `top` rows of a book by samples (ties by name), as the schema's `Summary`. */
export function summarizeSampleBookV1(book: any, policy?: Readonly<{
    version: number;
    drainMilliseconds: number;
    bucketsUptimeSeconds: number[];
    top: number;
    maximumKeys: number;
    maximumFrames: number;
}>): {
    samples: any;
    dropped: any;
    self: {
        parent?: any;
        name: any;
        file: any;
        line: number;
        samples: any;
    }[];
    inclusive: {
        parent?: any;
        name: any;
        file: any;
        line: number;
        samples: any;
    }[];
    attributed: {
        parent?: any;
        name: any;
        file: any;
        line: number;
        samples: any;
    }[];
};
/** 🔬️ Starts the sampling profiler of the JavaScript engine of this process (when it has one) and drains it every `drainMilliseconds` into one book per uptime bucket, so the slice report shows where the CPU of a worker goes early and late; the report source is `profile`. Off unless `SEMIO_SLICE_SAMPLER=on` (the engine's profiler walks the stack of the running thread; a worker does not carry it by default). Answers the function that stops it.
 * @param {{engine?:{startSamplingProfiler?:()=>void;samplingProfilerStackTraces?:()=>{traces?:unknown}|undefined};environment?:Record<string,string|undefined>;uptime?:()=>number;policy?:typeof SLICE_SAMPLER_POLICY_V1;setTimer?:(run:()=>void,milliseconds:number)=>{unref?:()=>void};clearTimer?:(timer:unknown)=>void}} [options]
 * @returns {()=>void} */
export function startSliceSamplerV1({ engine, environment, uptime, policy, setTimer, clearTimer }?: {
    engine?: {
        startSamplingProfiler?: () => void;
        samplingProfilerStackTraces?: () => {
            traces?: unknown;
        } | undefined;
    };
    environment?: Record<string, string | undefined>;
    uptime?: () => number;
    policy?: typeof SLICE_SAMPLER_POLICY_V1;
    setTimer?: (run: () => void, milliseconds: number) => {
        unref?: () => void;
    };
    clearTimer?: (timer: unknown) => void;
}): () => void;
/** 🔬️ The declared numbers of the sampling profile of a slice worker: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const SLICE_SAMPLER_POLICY_V1: Readonly<{
    version: number;
    drainMilliseconds: number;
    bucketsUptimeSeconds: number[];
    top: number;
    maximumKeys: number;
    maximumFrames: number;
}>;
export function createSampleBookV1(): {
    samples: number;
    dropped: number;
    self: Map<any, any>;
    inclusive: Map<any, any>;
    attributed: Map<any, any>;
};
export function sampleBucketV1(seconds: any, policy?: Readonly<{
    version: number;
    drainMilliseconds: number;
    bucketsUptimeSeconds: number[];
    top: number;
    maximumKeys: number;
    maximumFrames: number;
}>): number;
