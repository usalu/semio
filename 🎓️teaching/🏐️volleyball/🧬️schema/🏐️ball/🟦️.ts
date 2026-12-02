/** 🏐️ Typed twin of `🔣️.json` (`semio.volleyball.ball/v1`): the ball catalog entry and the flat numeric model the flight integrates.
 * @see ./🔣️.json — the normative JSON Schema (draft 2020-12)
 * @see ../../🗂️catalog/🏐️balls/🔣️.json — the handcrafted data */

/** 🌐️ Text in both shipped languages; no default language. */
export interface Text {
  readonly en: string;
  readonly de: string;
}

/** 🏷️ Provenance class of a number. */
export type Kind = "rule" | "literature" | "calibrated";

/** 📏️ A rule range with its nominal value. */
export interface Range {
  readonly min: number;
  readonly nominal: number;
  readonly max: number;
  readonly unit: string;
  readonly kind: Kind;
  readonly source: string;
}

/** 🏷️ A sourced scalar. */
export interface Parameter {
  readonly value: number;
  readonly unit: string;
  readonly kind: Kind;
  readonly source: string;
}

/** 🌬️ Sourced aerodynamic coefficients. */
export interface Aerodynamics {
  readonly dragSubcritical: Parameter;
  readonly dragSupercritical: Parameter;
  readonly reynoldsCriticalLow: Parameter;
  readonly reynoldsCriticalHigh: Parameter;
  readonly liftSpinSlope: Parameter;
  readonly liftSaturation: Parameter;
  readonly floatAmplitude: Parameter;
  readonly floatStrouhal: Parameter;
  readonly floatFrequencyRatio: Parameter;
  readonly floatSpinCutoff: Parameter;
  readonly spinTorque: Parameter;
}

/** 🏟️ Contact coefficients of the ball on one ground. */
export interface Surface {
  readonly restitution: Parameter;
  readonly friction: Parameter;
  readonly sink: Parameter;
}

/** 🏐️ One ball of the catalog. */
export interface BallSpec {
  readonly id: string;
  readonly discipline: "indoor" | "beach";
  readonly name: Text;
  readonly mass: Range;
  readonly circumference: Range;
  readonly pressure: Range;
  readonly aerodynamics: Aerodynamics;
  readonly surfaces: { readonly floor: Surface; readonly sand: Surface };
}

/** 📚️ The catalog document. */
export interface BallCatalog {
  readonly balls: readonly BallSpec[];
}
