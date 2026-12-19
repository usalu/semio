import Foundation
import PDFKit
import AppKit

/// 🖼️ Rasterizes every page of a PDF to PNG at the given DPI: rasterize.swift <pdf> <outdir> [dpi]
let args = CommandLine.arguments
let doc = PDFDocument(url: URL(fileURLWithPath: args[1]))!
let out = URL(fileURLWithPath: args[2])
let scale = (args.count > 3 ? Double(args[3])! : 150) / 72
try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
for i in 0..<doc.pageCount {
  let page = doc.page(at: i)!, box = page.bounds(for: .mediaBox)
  let w = Int(box.width * scale), h = Int(box.height * scale)
  let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  let ctx = NSGraphicsContext(bitmapImageRep: rep)!.cgContext
  ctx.setFillColor(NSColor.white.cgColor); ctx.fill(CGRect(x: 0, y: 0, width: w, height: h))
  ctx.scaleBy(x: scale, y: scale)
  page.draw(with: .mediaBox, to: ctx)
  try rep.representation(using: .png, properties: [:])!.write(to: out.appendingPathComponent(String(format: "p%02d.png", i + 1)))
}
