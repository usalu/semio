// 🚪️ IoEntryDescriptor[] mirror for `s.writer.writer@1/*`, in the order of the Rust `io()` entries (`🦀️.rs`).
import type { IoEntryDescriptor } from "@semio-tech/framework/io/schema";

const writer = { artifactKind: "s.writer.writer", standard: "1", subset: "*" };
const txt = { artifactKind: "framework.io.text", standard: "utf-8", subset: "*" };
const json = { artifactKind: "s.stdio.json", standard: "rfc8259", subset: "*" };
const md = { artifactKind: "s.stdio.md", standard: "commonmark", subset: "*" };
const pdf = { artifactKind: "s.stdio.pdf", standard: "1.4", subset: "base" };
const docx = { artifactKind: "s.stdio.docx", standard: "ecma-376", subset: "*" };
const semioDocument = { artifactKind: "s.stdio.semio", standard: "v1", subset: "document" };
const semioText = { artifactKind: "s.stdio.semio", standard: "v1", subset: "text" };

export const ioEntries: IoEntryDescriptor[] = [
  { from: txt, into: writer, fidelity: "Lossy", sniffs: true },
  { from: writer, into: txt, fidelity: "Lossy", sniffs: false },
  { from: json, into: writer, fidelity: "Exact", sniffs: true },
  { from: writer, into: json, fidelity: "Exact", sniffs: false },
  { from: md, into: writer, fidelity: "Lossy", sniffs: true },
  { from: writer, into: md, fidelity: "Lossy", sniffs: false },
  { from: pdf, into: writer, fidelity: "Lossy", sniffs: true },
  { from: writer, into: pdf, fidelity: "Lossy", sniffs: false },
  { from: docx, into: writer, fidelity: "Lossy", sniffs: true },
  { from: writer, into: docx, fidelity: "Lossy", sniffs: false },
  { from: semioDocument, into: writer, fidelity: "Lossy", sniffs: true },
  { from: writer, into: semioDocument, fidelity: "Lossy", sniffs: false },
  { from: semioText, into: writer, fidelity: "Lossy", sniffs: true },
  { from: writer, into: semioText, fidelity: "Lossy", sniffs: false },
];
