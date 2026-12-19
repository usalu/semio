import Foundation
import AppKit

/// 🖼️ Prints the outer frame box of each page PNG in points (rendered at dpi) as left, top, right, bottom margins: frame.swift <dpi> <png>...
let a = CommandLine.arguments
let scale = 72.0 / Double(a[1])!
for path in a.dropFirst(2) {
  let rep = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: path)))!
  let w = rep.pixelsWide, h = rep.pixelsHigh
  let paper = rep.colorAt(x: 2, y: 2)!
  func ink(_ x: Int, _ y: Int) -> Bool { let c = rep.colorAt(x: x, y: y)!; return abs(c.redComponent - paper.redComponent) + abs(c.greenComponent - paper.greenComponent) + abs(c.blueComponent - paper.blueComponent) > 0.15 }
  let mx = w / 2, my = h / 2
  let left = (0..<w).first { ink($0, my) }!, right = (0..<w).reversed().first { ink($0, my) }!
  let top = (0..<h).first { ink(mx, $0) }!, bottom = (0..<h).reversed().first { ink(mx, $0) }!
  print(String(format: "%@ left %.2f top %.2f right %.2f bottom %.2f", (path as NSString).lastPathComponent, Double(left) * scale, Double(top) * scale, Double(w - 1 - right) * scale, Double(h - 1 - bottom) * scale))
}
