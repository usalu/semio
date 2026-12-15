/** ⏱️ Counts elapsed batch milliseconds by phase, including active work. @see ../🧬️schema/🔣️.json */
export function createInferenceInventoryTimingsV1(clock?: () => number): {
    batch: () => (stage: any) => void;
    stats: () => any;
    body: (operation: any) => () => void;
    bodyOperations: () => any;
    native: Readonly<{
        preVerify: import("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/⏱️verification/🟦️.ts").NativeStorageVerificationObserverV1;
        postVerify: import("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/⏱️verification/🟦️.ts").NativeStorageVerificationObserverV1;
    }>;
    verification: () => {
        preVerify: Readonly<Record<string, Readonly<Record<string, Readonly<{
            started: number;
            active: number;
            milliseconds: number;
        }>>>>>;
        postVerify: Readonly<Record<string, Readonly<Record<string, Readonly<{
            started: number;
            active: number;
            milliseconds: number;
        }>>>>>;
    };
};
