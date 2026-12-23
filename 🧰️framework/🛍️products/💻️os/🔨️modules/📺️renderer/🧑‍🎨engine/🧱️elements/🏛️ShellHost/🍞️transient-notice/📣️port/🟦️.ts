/** 📣️ How a surface host inside the shell raises the shell's one transient notice; `null` outside a shell. */
import * as React from "../../../⚛️react-port/🟦️.ts";
import type { Severity } from "@semio-tech/framework";

export type RaiseTransientNotice = (message: string, kind?: Severity, code?: string) => void;

export const TransientNoticePortContext = React.createContext<RaiseTransientNotice | null>(null);
