import Foundation
import AppKit

/// 🎨 Rasterizes one SVG to a PNG of the given pixel width at its viewBox aspect: svg.swift <svg> <png> <width>
let args = CommandLine.arguments
let image = NSImage(contentsOf: URL(fileURLWithPath: args[1]))!
let w = Int(args[3])!, h = Int((Double(w) * image.size.height / image.size.width).rounded())
let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: w, pixelsHigh: h, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
image.draw(in: NSRect(x: 0, y: 0, width: w, height: h))
NSGraphicsContext.restoreGraphicsState()
try FileManager.default.createDirectory(at: URL(fileURLWithPath: args[2]).deletingLastPathComponent(), withIntermediateDirectories: true)
try rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[2]))
