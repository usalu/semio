/** 🎚️ Shared turbulence and tracer defaults for the transport solver and controls. */
import type { Turbulence } from "../🌬️ambient/🟦️.ts";

/** 🌪️ The default turbulence: σ_u = max(0.1·wind, 0.03 m/s) with a 1 s Lagrangian time scale (illustrative). */
export const DEFAULT_TURBULENCE: Turbulence = { intensity: 0.1, floorMS: 0.03, lagrangianTimeS: 1 };

/** ⏱️ Seconds between two tracers on one stream. */
export const TRACER_PERIOD_S = 1.5;

/** 📸️ Seconds of travel a tracer streak covers. */
export const TRACER_EXPOSURE_S = 0.4;
