/** 🌐️ Exposes the staged real browser wire decoder to the isolated browser test. */
import {wireHostEffect} from '../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts';
(globalThis as typeof globalThis & {clipboardWire: typeof wireHostEffect}).clipboardWire=wireHostEffect;
